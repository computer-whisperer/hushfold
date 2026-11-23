//! Steam, in the builds made for it (`--features steam`; the app id is in
//! `steam/ids.env`): the Steamworks client started before anything else, its callbacks
//! run each frame, Steam's overlay pausing play, and achievements unlocked from what a
//! game has done. Built without it, with Steam not running, or with `HUSHFOLD_STEAM=0`,
//! there is no client and every call does nothing: the game plays the same.

use crate::game::Game;

/// What Steam had to say this frame.
#[derive(Default)]
pub struct Events {
    /// Steam's overlay came up over the game (Shift+Tab, or the Steam button).
    pub overlay_opened: bool,
}

#[cfg(feature = "steam")]
pub use with::Steam;
#[cfg(not(feature = "steam"))]
pub use without::Steam;

#[cfg(feature = "steam")]
mod with {
    use super::*;
    use steamworks::{CallbackResult, Client};

    /// The app the game is built for (480, Valve's Spacewar, until Hushfold has one).
    const APP_ID: u32 = match u32::from_str_radix(env!("HUSHFOLD_STEAM_APP_ID"), 10) {
        Ok(id) => id,
        Err(_) => panic!("steam/ids.env: APP_ID is not a number"),
    };

    /// How often the achievements are checked against the game, in seconds.
    const SYNC_SECS: f32 = 2.0;

    /// Whether a game has earned an achievement.
    type Earned = fn(&Game) -> bool;

    /// The achievements, by their API names in Steamworks, each with whether a game has
    /// earned it. Earned is read from the game as it stands, as its celebrations are, so
    /// a save played before Steam, or while Steam was away, unlocks what it earned when
    /// next played with it. None yet: the list is still to be settled.
    const ACHIEVEMENTS: &[(&str, Earned)] = &[];

    #[derive(Default)]
    pub struct Steam {
        client: Option<Client>,
        /// The player's stats and achievements have come from Steam; until they have,
        /// none can be unlocked. Steam fetches them as the game starts, and doesn't
        /// always say when they are in (no `UserStatsReceived` when it had them
        /// already), so this is asked of it until they are.
        stats: bool,
        unlocks: Unlocks,
        since_sync: f32,
    }

    /// How the achievements stand with Steam in this run.
    #[derive(Default)]
    struct Unlocks {
        /// Unlocked and stored: not tried again.
        told: Vec<bool>,
        /// Tried and failed (said once; tried again at each sync).
        warned: Vec<bool>,
    }

    impl Unlocks {
        fn new() -> Unlocks {
            let none = vec![false; ACHIEVEMENTS.len()];
            Unlocks {
                told: none.clone(),
                warned: none,
            }
        }

        /// Unlock the achievements `game` has earned that aren't yet stored (one Steam
        /// has already is unlocked again, which changes nothing).
        fn sync(&mut self, client: &Client, game: &Game) {
            let stats = client.user_stats();
            let mut set = Vec::new();
            for (i, &(name, earned)) in ACHIEVEMENTS.iter().enumerate() {
                if self.told[i] || !earned(game) {
                    continue;
                }
                match stats.achievement(name).set() {
                    Ok(()) => set.push(i),
                    Err(()) => self.warn(i, "couldn't unlock it (no such name, or no stats)"),
                }
            }
            if set.is_empty() {
                return;
            }
            // Sends them, and has the overlay say so; until it has, they are set again.
            let stored = stats.store_stats().is_ok();
            for i in set {
                if stored {
                    self.told[i] = true;
                } else {
                    self.warn(i, "couldn't store it");
                }
            }
        }

        fn warn(&mut self, i: usize, what: &str) {
            if !std::mem::replace(&mut self.warned[i], true) {
                eprintln!("hushfold: Steam: {}: {what}; trying again", ACHIEVEMENTS[i].0);
            }
        }
    }

    /// Whether to start Steam: never with `HUSHFOLD_STEAM=0`, and in scripted runs only
    /// with `HUSHFOLD_STEAM=1` (their cheats would unlock achievements on the account).
    fn wanted(scripted: bool) -> bool {
        match std::env::var("HUSHFOLD_STEAM").as_deref() {
            Ok("0") => false,
            Ok("1") => true,
            _ => !scripted,
        }
    }

    impl Steam {
        /// Start the client. Call before any thread is started: it sets environment
        /// variables (the app id, for the client to read), and the overlay hooks the
        /// graphics device only if Steam was started before it was made.
        pub fn init(scripted: bool) -> Steam {
            if !wanted(scripted) {
                return Steam::default();
            }
            match Client::init_app(APP_ID) {
                Ok(client) => {
                    let overlay = client.utils().is_overlay_enabled();
                    eprintln!(
                        "hushfold: Steam: app {APP_ID}, overlay {}",
                        if overlay { "on" } else { "off" }
                    );
                    Steam {
                        client: Some(client),
                        unlocks: Unlocks::new(),
                        ..Steam::default()
                    }
                }
                Err(e) => {
                    eprintln!("hushfold: no Steam ({e}); playing without it");
                    Steam::default()
                }
            }
        }

        /// Run Steam's callbacks, and every few seconds tell it of achievements earned.
        pub fn frame(&mut self, dt: f32, game: &Game) -> Events {
            let mut events = Events::default();
            let Some(client) = &self.client else { return events };
            client.process_callbacks(|cb| match cb {
                CallbackResult::GameOverlayActivated(o) => events.overlay_opened |= o.active,
                CallbackResult::UserStatsReceived(s) if s.result.is_err() => {
                    eprintln!("hushfold: Steam: no stats ({:?})", s.result)
                }
                _ => {}
            });
            self.since_sync += dt;
            if self.since_sync < SYNC_SECS {
                return events;
            }
            self.since_sync = 0.0;
            if !self.stats {
                // None are counted until the stats are in.
                let n = client.user_stats().get_num_achievements().unwrap_or(0);
                if n == 0 {
                    return events;
                }
                self.stats = true;
                eprintln!("hushfold: Steam: stats in, {n} achievements");
            }
            self.unlocks.sync(client, game);
            events
        }

        /// Bring up Steam's overlay (scripted runs' `steam overlay`, to try it).
        pub fn open_overlay(&self) {
            if let Some(client) = &self.client {
                client.friends().activate_game_overlay("Friends");
            }
        }
    }
}

#[cfg(not(feature = "steam"))]
mod without {
    use super::*;

    /// Built without Steam: nothing to start and nothing to say.
    #[derive(Default)]
    pub struct Steam;

    impl Steam {
        pub fn init(_scripted: bool) -> Steam {
            Steam
        }

        pub fn frame(&mut self, _dt: f32, _game: &Game) -> Events {
            Events::default()
        }

        pub fn open_overlay(&self) {}
    }
}
