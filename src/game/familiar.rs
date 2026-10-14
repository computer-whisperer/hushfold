//! Familiars: folded-paper birds that work round a post you choose. A shelver (a
//! crane) files loose books lying near its post whose shelves are a short walk from
//! it; a courier (a swift) carries books lying near its post to where they are
//! wanted: a shelver that can file them, or else their room. Unposted, a familiar
//! rides on your shoulder.
//!
//! A familiar that finds nothing to do for two minutes folds up and comes back to
//! the shoulder.
//!
//! Every trip follows the walking routes of the nav grid from the post (its
//! `Field`), at flying height, straightened where the line is clear to sight, so a
//! familiar goes through doorways and up the stairs, or over a railing and across
//! the well, but never through a wall or a floor.
//!
//! Each is drawn as a folded-paper bird (`gfx::crane`): a shelver a crane, a courier a
//! smaller swift, each familiar of a role folded from a paper of its own. How it is
//! drawn (`Look`) follows what it does without touching it.

use super::*;
use crate::audio::DOWNSTROKE;
use crate::gfx::crane::{Crane, Fold, Paper, Print};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_4, TAU};

/// Familiar Wings by level: (flight speed in m/s, books carried, how far round its
/// post a familiar takes books from, how far on foot from its post a shelver files).
/// Doubled from the first cut (2.6 m/s and 2 books at first), under which familiars
/// shelved ~6% of the Great Library and the familiars path was the slowest.
pub(super) const WINGS: [(f32, usize, f32, f32); 3] = [(3.5, 4, 4.0, 10.0), (4.8, 6, 5.0, 12.0), (6.0, 10, 6.0, 14.0)];
/// Flying height above the floor along a route.
const FLY_H: f32 = 1.7;
/// Height of a perch's top above the floor.
const PERCH_H: f32 = 1.25;
/// How far a familiar is from where it is going when it has arrived.
const ARRIVE: f32 = 0.25;
/// How far round the spot it flew to a familiar takes books from.
const GRASP: f32 = 0.8;
/// How near the shelver a courier would take it to a book already lies (a pile set
/// down there spreads this far).
const SETTLED: f32 = 2.5;
/// Seconds a posted familiar finds nothing to do before it comes back to the shoulder.
const IDLE_HOME: f32 = 120.0;
/// Height of the tray on top of a perch, which a perched bird sits in.
const TRAY: f32 = 1.16;
/// A riding familiar's size, to a posted one's.
const RIDING: f32 = 0.55;
/// A posted familiar's light: how far it reaches, and how bright it is.
const LAMP: (f32, f32) = (3.5, 0.8);
/// How bright the one light those riding share is.
const RIDERS_GLOW: f32 = 0.25;
/// Seconds G is held before the chooser opens (a shorter press is a tap).
const CHOOSE: f32 = 0.25;
/// How far the look leans (radians it would have turned) to pick the kind on that
/// side; it leans at most twice that, so turning back picks the other at once.
const LEAN: f32 = 0.05;
/// Seconds a reach is kept before it is found again (books come and go).
const REFRESH: f32 = 1.0;
/// How far the spot aimed at moves (walking, choosing) before a reach is found anew.
const MOVED: f32 = 0.3;
/// Books a frame a reach is found for (`Finding`): about a millisecond's worth.
const BUDGET: usize = 800;
/// The most books a reach marks, nearest first.
const MARKED: usize = 300;
/// The papers shelvers are folded from, one each: pages of the library's own, in
/// tints that tell them apart across a room (a page of writing, an old map, a song,
/// a star chart, a letter on rose paper).
const SHELVER_PAPERS: [Paper; 5] = [
    Paper {
        tint: [0.8, 0.74, 0.6],
        print: Print::Text,
    },
    Paper {
        tint: [0.66, 0.44, 0.2],
        print: Print::Map,
    },
    Paper {
        tint: [0.3, 0.62, 0.3],
        print: Print::Music,
    },
    Paper {
        tint: [0.25, 0.42, 0.8],
        print: Print::StarChart,
    },
    Paper {
        tint: [0.8, 0.3, 0.35],
        print: Print::Text,
    },
];
/// And couriers': deep blues printed with patterns in light ink.
const COURIER_PAPERS: [Paper; 4] = [
    Paper {
        tint: [0.05, 0.08, 0.32],
        print: Print::Dots,
    },
    Paper {
        tint: [0.02, 0.19, 0.24],
        print: Print::Waves,
    },
    Paper {
        tint: [0.1, 0.17, 0.45],
        print: Print::Stripes,
    },
    Paper {
        tint: [0.13, 0.06, 0.3],
        print: Print::Checks,
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Shelver,
    Courier,
}

impl Role {
    /// The skill whose level says how many there are.
    pub(super) fn skill(self) -> Upg {
        match self {
            Role::Shelver => Upg::Shelver,
            Role::Courier => Upg::Courier,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Role::Shelver => "shelver",
            Role::Courier => "courier",
        }
    }

    /// The colour of its paper's glow and its light.
    pub fn light(self) -> [f32; 3] {
        match self {
            Role::Shelver => [1.0, 0.82, 0.55],
            Role::Courier => [0.55, 0.68, 1.0],
        }
    }

    /// How it is folded, and its size posted.
    fn fold(self) -> (Fold, f32) {
        match self {
            Role::Shelver => (Fold::Crane, 1.2),
            Role::Courier => (Fold::Swift, 1.05),
        }
    }

    /// Its wingbeats a second flying steadily, and how long it glides between bouts of
    /// beating (seconds, least and most).
    fn wingbeat(self) -> (f32, (f32, f32)) {
        match self {
            Role::Shelver => (1.9, (0.6, 1.3)),
            Role::Courier => (2.9, (0.35, 0.8)),
        }
    }

    /// The papers its familiars are folded from, in the order they come.
    fn papers(self) -> &'static [Paper] {
        match self {
            Role::Shelver => &SHELVER_PAPERS,
            Role::Courier => &COURIER_PAPERS,
        }
    }
}

/// G held down (`Game::posting`). Released within `CHOOSE` it is a tap, posting the
/// familiar riding longest; held, with one riding, a chooser opens by the crosshair,
/// the view holds still, and leaning the look left picks a shelver, right a courier,
/// posted at the floor aimed at on release.
#[derive(Clone, Copy, Debug)]
pub struct Posting {
    /// Seconds held.
    held: f32,
    /// Whether the chooser is open, how far the look has leant in it (radians, left
    /// negative), and the kind it would post.
    pub open: bool,
    lean: f32,
    pub choice: Role,
}

/// What a familiar of `role` posted at `at` does there (`Game::reach`): the books it
/// would take, and where it would take them, found by the same tests its work makes,
/// so what is shown is what it does.
pub struct Reach {
    pub role: Role,
    /// The post, its level, and how far round it the familiar takes books.
    pub at: Vec3,
    level: usize,
    pub radius: f32,
    /// How many loose books lie in reach, and those it would take, nearest first.
    pub lying: usize,
    pub takes: Vec<u32>,
    /// A shelver's: the case sides it files to (an end or the middle a walk from its
    /// post within its reach).
    pub faces: Vec<u32>,
    /// A courier's: where it would carry them (a shelver's post, a room's drop, the
    /// Arcanum's door), how many to each, and what to call each.
    pub goals: Vec<(Vec3, usize, String)>,
    /// The posted familiar this is (`None`: the one being chosen), and the game time
    /// it was found.
    pub of: Option<usize>,
    when: f32,
}

/// A reach being found (`Game::finding`), `BUDGET` books a frame, nearest first, so
/// that thousands in a heap cost no frame much: the reach so far, the books lying in
/// it, and how many have been looked at.
pub(in crate::game) struct Finding {
    reach: Reach,
    near: Vec<u32>,
    next: usize,
}

/// Where a posted familiar works from: a spot on the floor, and walking distances
/// from it.
pub(in crate::game) struct Post {
    pub(super) at: Vec3,
    level: usize,
    field: Field,
}

#[derive(Clone, Copy, PartialEq)]
enum Task {
    /// At its post (or riding), looking for work now and then.
    Idle,
    /// To the books round a point, to take those bound for `goal` (a courier) or
    /// those it can file (a shelver, `goal` unused).
    Fetch { at: Vec3, goal: Vec3 },
    /// Carrying books to set them down at a point.
    Deliver(Vec3),
    /// Filing what it carries, one slot after another.
    File,
    /// Back to its post.
    Home,
}

pub(super) struct Familiar {
    pub(super) role: Role,
    pub(super) post: Option<Post>,
    pub(super) pos: Vec3,
    vel: Vec3,
    task: Task,
    carry: Vec<u32>,
    /// Points still to fly through, the next last.
    path: Vec<Vec3>,
    phase: f32,
    rest: f32,
    /// Game time it last took to the shoulder; the longest riding is posted first.
    riding_since: f32,
    /// Riding, where it is from the eye in the body's frame (turned with the body's
    /// yaw); `None` until it first rides on from where it is.
    ride: Option<Vec3>,
    /// Seconds it has sat at its post finding nothing to do.
    pub(super) idle: f32,
    pub(super) look: Look,
    /// Books it has set down where they were wanted (a courier); for the pacing bot.
    #[cfg(test)]
    pub(super) delivered: u32,
}

impl Familiar {
    /// Settle on its perch at once (on loading), with nothing to do yet.
    pub(super) fn perch(&mut self) {
        if let Some(post) = &self.post {
            self.pos = post.at + Vec3::Y * PERCH_H;
            self.path.clear();
            self.task = Task::Idle;
            self.rest = 0.5;
            self.look.size = self.role.fold().1;
            self.look.settled = 1.0;
        }
    }

    /// Posted and off its perch, or beating its wings: heard.
    pub(super) fn on_the_wing(&self) -> bool {
        self.post.is_some() && (self.look.settled < 0.5 || self.look.flap > 0.01)
    }

    /// Which of the Unfold and Fold sounds it makes (`Sfx`): its role's, each
    /// familiar of a role one of three.
    fn voice(&self, i: usize) -> usize {
        self.role as usize * 3 + i % 3
    }

    /// Ease how familiar `i` is drawn toward what it is doing, `dt` seconds on, at
    /// game time `t`: `speed` is how fast familiars fly, `(eye, yaw)` the player's.
    fn animate(&mut self, i: usize, dt: f32, speed: f32, (eye, yaw): (Vec3, f32), t: f32) {
        let (cruise, (short, long)) = self.role.wingbeat();
        let ease = |rate: f32| 1.0 - libm::expf(-dt * rate);
        let v = self.vel;
        let l = &mut self.look;
        let accel = (v - l.was) / dt.max(1e-4);
        l.was = v;
        let level = Vec2::new(v.x, v.z).length();
        // Working hard (speeding up, climbing, swinging round a corner), or slowing
        // to arrive, which it flares for.
        let effort = (accel.length() / (speed * 3.0)).max(v.y / speed * 2.0).clamp(0.0, 1.0);
        let flare = (-accel.dot(v.normalize_or_zero()) / (speed * 2.5)).clamp(0.0, 1.0);
        let perch = self.post.as_ref().map(|p| p.at + Vec3::Y * PERCH_H);
        let riding = perch.is_none();
        // Idle at its perch (it stops within `ARRIVE` of the point over it).
        let perched = perch.is_some_and(|p| self.task == Task::Idle && self.pos.distance(p) < ARRIVE * 2.0);
        let hovering = !riding && !perched && self.rest > 0.0;
        let flying = !riding && !perched && !hovering;
        // It faces along its flight; on its perch half toward the player nearby (to
        // one side or the other, so its shape shows), or else about it; riding, the
        // way the player looks.
        let target = if riding {
            yaw
        } else if level > 0.3 {
            libm::atan2f(v.x, -v.z)
        } else if perched {
            let to = eye - self.pos;
            if to.length() < 8.0 {
                libm::atan2f(to.x, -to.z) + if hash(i, 0) < 0.5 { 0.9 } else { -0.9 }
            } else {
                hash(i, (t / 6.0) as u32) * TAU
            }
        } else {
            l.heading
        };
        let rate = if flying {
            8.0
        } else if riding {
            6.0
        } else {
            2.0
        };
        let turn = wrap(target - l.heading) * ease(rate);
        l.heading = wrap(l.heading + turn);
        // Banking into a turn as it would to make it at its speed; nose up climbing,
        // flaring to land and hovering.
        let bank = if flying {
            (-turn / dt.max(1e-4) * level * 0.08).clamp(-0.7, 0.7)
        } else {
            0.0
        };
        l.bank += (bank - l.bank) * ease(6.0);
        let pitch = if hovering {
            0.3
        } else if flying {
            libm::atan2f(v.y, level) * 0.6 + 0.35 * flare
        } else {
            0.0
        };
        l.pitch += (pitch - l.pitch) * ease(5.0);
        // Wings: beating in bouts with a glide between when it flies steadily, quicker
        // and harder when it works, fast to hover, held still on the perch but for a
        // stretch now and then, and riding.
        if l.glide > 0.0 && (!flying || effort > 0.3 || flare > 0.2) {
            l.glide = 0.0;
        }
        let stretch = perched && hash(i ^ 0x51, (t / 7.0) as u32) < 0.3 && (t / 7.0).fract() < 0.2;
        let (flap, rate) = if hovering {
            (1.0, cruise * 1.5)
        } else if flying && l.glide <= 0.0 {
            let work = effort.max(flare);
            (0.65 + 0.35 * work, cruise * (0.8 + 0.06 * level) * (1.0 + 0.5 * work))
        } else if stretch {
            (0.6, cruise * 0.7)
        } else {
            (0.0, l.rate)
        };
        l.flap += (flap - l.flap) * ease(8.0);
        l.rate += (rate - l.rate) * ease(4.0);
        if l.glide > 0.0 {
            l.glide -= dt;
        } else {
            l.phase += l.rate * dt;
            if l.phase >= 1.0 {
                l.phase = l.phase.fract();
                // A beat done: flying steadily, it glides after a few.
                if flying && effort < 0.15 && flare < 0.1 && level > speed * 0.7 {
                    if l.beats == 0 {
                        l.glide = short + (long - short) * hash(i, l.glides);
                        l.glides += 1;
                        l.beats = 2 + (hash(i ^ 0xb7, l.glides) * 3.0) as u32;
                        l.phase = 0.0;
                    } else {
                        l.beats -= 1;
                    }
                }
            }
        }
        let (raise, wrist) = if riding {
            (0.75, 0.2)
        } else if perched {
            (0.3, -0.35)
        } else if hovering {
            (0.25, 0.0)
        } else {
            (0.12, 0.06)
        };
        l.raise += (raise - l.raise) * ease(6.0);
        l.wrist += (wrist - l.wrist) * ease(6.0);
        let size = self.role.fold().1 * if riding { RIDING } else { 1.0 };
        l.size += (size - l.size) * ease(3.0);
        let settled = if perched { 1.0 } else { 0.0 };
        l.settled += (settled - l.settled) * ease(6.0);
    }
}

/// How a familiar's bird is drawn, eased from frame to frame toward what it is doing:
/// for drawing, and the sound of its wings, only (nothing it does depends on it).
#[derive(Clone, Copy)]
pub(super) struct Look {
    /// Where its wings are in their beat (0 to 1 from the top of the stroke, the
    /// downstroke first), beats a second, and how hard they beat (0 held still).
    phase: f32,
    rate: f32,
    flap: f32,
    /// Seconds left of the glide it is in, beats to go before it may glide again, and
    /// glides so far (which pick the next one's length).
    glide: f32,
    beats: u32,
    glides: u32,
    /// Which way it faces (radians from -z toward +x), how far it banks (the right
    /// wing down negative), and how far its nose is up.
    heading: f32,
    bank: f32,
    pitch: f32,
    /// Its wings at rest (raised at the root, and at the wrist), its size, and how far
    /// it has settled into its perch's tray (0 to 1).
    raise: f32,
    wrist: f32,
    size: f32,
    settled: f32,
    /// Its velocity a frame ago.
    was: Vec3,
}

impl Look {
    /// Its beat as heard: where the wings are in it, how fast that moves on (not at
    /// all while it glides, the wings held), and how hard they beat.
    pub(super) fn beat(&self) -> (f32, f32, f32) {
        let rate = if self.glide > 0.0 { 0.0 } else { self.rate };
        (self.phase, rate, self.flap)
    }

    /// Riding, wings raised, facing `heading`.
    fn new(role: Role, heading: f32) -> Self {
        Look {
            phase: 0.0,
            rate: role.wingbeat().0,
            flap: 0.0,
            glide: 0.0,
            beats: 3,
            glides: 0,
            heading,
            bank: 0.0,
            pitch: 0.0,
            raise: 0.75,
            wrist: 0.2,
            size: role.fold().1 * RIDING,
            settled: 0.0,
            was: Vec3::ZERO,
        }
    }
}

/// Where wings are in a beat at `phase` (0 to 1 from the top): from 1 at the top down
/// to -1 at the bottom over the downstroke, and back up.
fn stroke(phase: f32) -> f32 {
    let p = phase.rem_euclid(1.0);
    if p < DOWNSTROKE {
        libm::cosf(PI * p / DOWNSTROKE)
    } else {
        -libm::cosf(PI * (p - DOWNSTROKE) / (1.0 - DOWNSTROKE))
    }
}

/// A number in 0..1 picked by `a` and `b`, the same each time: familiars' looks take
/// nothing from the game's random numbers, which their work draws on.
fn hash(a: usize, b: u32) -> f32 {
    let mut x = (a as u32).wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// An angle brought into -π..π.
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

impl Game {
    /// The numbers behind a familiar skill's Grimoire entry: what a shelver or a
    /// courier does, at the Familiar Wings in use; and each level of the Wings.
    pub fn familiar_detail(&self, u: Upg) -> Option<String> {
        let (_, cap, radius, walk) = WINGS[self.level(Upg::Wings) as usize];
        let at = match self.level(Upg::Wings) {
            0 => "It takes".to_string(),
            l => format!("At Familiar Wings {}, it takes", ["I", "II"][l as usize - 1]),
        };
        let home = "With nothing to do for two minutes, it comes back to you.";
        match u {
            Upg::Shelver => Some(format!(
                "{at} the loose books lying within {radius:.0} m of its post whose shelves are within a {walk:.0} m walk of it, {cap} at a time, and files them; it leaves folios. {home}"
            )),
            Upg::Courier => Some(format!(
                "{at} the loose books lying within {radius:.0} m of its post, {cap} at a time, to a shelver that can file them, or else to their room; it leaves folios, books of rooms still veiled, and books already where it would take them. {home}"
            )),
            Upg::Wings => {
                let level = |(speed, cap, radius, walk): (f32, usize, f32, f32)| {
                    format!("{speed} m/s, {cap} books, {radius:.0} m round the post, a {walk:.0} m walk to file")
                };
                let names = ["Unlearned", "I", "II"];
                let lines: Vec<String> = (WINGS.iter().zip(names))
                    .map(|(&w, n)| format!("{n}: {}", level(w)))
                    .collect();
                Some(lines.join("\n"))
            }
            _ => None,
        }
    }

    /// Where familiar `i` is posted, if it is.
    pub fn familiar_post(&self, i: usize) -> Option<Vec3> {
        self.familiars.get(i)?.post.as_ref().map(|p| p.at)
    }

    /// Each familiar's role, and whether it is posted.
    pub fn familiars(&self) -> impl Iterator<Item = (Role, bool)> + '_ {
        self.familiars.iter().map(|f| (f.role, f.post.is_some()))
    }

    /// As many familiars of `role` as its skill's level in use: new ones ride with
    /// you, and ones turned away set down what they carry and fold away, those
    /// riding first.
    pub(super) fn fit_familiars(&mut self, role: Role) {
        let want = self.level(role.skill()) as usize;
        let have = self.familiars.iter().filter(|f| f.role == role).count();
        for _ in have..want {
            self.spawn_familiar(role);
        }
        for _ in want..have {
            let Some(i) = (0..self.familiars.len())
                .rev()
                .filter(|&i| self.familiars[i].role == role)
                .min_by_key(|&i| self.familiars[i].post.is_some())
            else {
                break;
            };
            self.burst(self.familiars[i].pos, 14, role.light(), 0.8);
            self.recall(i);
            self.familiars.remove(i);
        }
    }

    /// A new familiar of `role`, riding on the shoulder.
    pub(super) fn spawn_familiar(&mut self, role: Role) {
        let p = self.player.eye() + self.player.right() * 0.5;
        self.familiars.push(Familiar {
            role,
            post: None,
            pos: p,
            vel: Vec3::ZERO,
            task: Task::Idle,
            carry: Vec::new(),
            path: Vec::new(),
            phase: self.rng.gen_range(0.0..10.0f32),
            rest: 0.5,
            riding_since: self.time,
            ride: None,
            idle: 0.0,
            look: Look::new(role, self.player.yaw),
            #[cfg(test)]
            delivered: 0,
        });
    }

    /// G, pressed and held (`Posting`): pressed at a posted familiar it takes that one
    /// back at once; else a tap posts the familiar riding longest at the floor aimed
    /// at, and a hold opens the chooser, which posts the kind chosen on release.
    pub(super) fn update_posting(&mut self, dt: f32, input: &Input, audio: &mut Audio) {
        if input.post_pressed {
            // Pressed while held: let go and pressed again within a frame.
            if let Some(p) = self.posting.take() {
                self.let_go(p, audio);
            }
            if let Aim::Familiar(i) = self.aim {
                self.take_back(i, audio);
                return;
            }
            self.posting = Some(Posting {
                held: 0.0,
                open: false,
                lean: 0.0,
                choice: Role::Shelver,
            });
        }
        let Some(mut p) = self.posting else { return };
        if !input.post_down {
            self.posting = None;
            self.let_go(p, audio);
            return;
        }
        p.held += dt;
        if !p.open
            && p.held >= CHOOSE
            && let Some(i) = self.longest_riding(None)
        {
            p.open = true;
            p.choice = self.familiars[i].role;
            audio.play(Sfx::Tick, 0.2);
        }
        if p.open {
            p.lean = (p.lean + input.look.x).clamp(-2.0 * LEAN, 2.0 * LEAN);
            let side = match p.lean {
                l if l <= -LEAN => Some(Role::Shelver),
                l if l >= LEAN => Some(Role::Courier),
                _ => None,
            };
            if let Some(role) = side.filter(|&r| r != p.choice && self.longest_riding(Some(r)).is_some()) {
                p.choice = role;
                audio.play(Sfx::Tick, 0.2);
            }
        }
        self.posting = Some(p);
    }

    /// The familiar riding longest (of `role`, if given).
    fn longest_riding(&self, role: Option<Role>) -> Option<usize> {
        (0..self.familiars.len())
            .filter(|&i| self.familiars[i].post.is_none() && role.is_none_or(|r| self.familiars[i].role == r))
            .min_by(|&a, &b| {
                self.familiars[a]
                    .riding_since
                    .total_cmp(&self.familiars[b].riding_since)
            })
    }

    /// G let go: a tap at a posted familiar takes it back (as its tip says), else the
    /// familiar riding longest, of the kind chosen if the chooser was open, is posted at
    /// the floor aimed at.
    fn let_go(&mut self, p: Posting, audio: &mut Audio) {
        match self.aim {
            Aim::Familiar(i) if !p.open => self.take_back(i, audio),
            _ => self.post_riding(p.open.then_some(p.choice), audio),
        }
    }

    /// Posted familiar `i` comes back to the shoulder.
    fn take_back(&mut self, i: usize, audio: &mut Audio) {
        self.recall(i);
        audio.play_pitched(Sfx::Fold, 0.4, self.familiars[i].voice(i));
    }

    /// Where G would post a familiar: the open floor aimed at, near enough, past no
    /// ward; or else why not.
    fn post_spot(&self) -> Result<Vec3, &'static str> {
        let at = self
            .aimed_floor()
            .ok_or("Aim at open floor nearby to post a familiar.")?;
        if self.quieted(Magic::Familiars, at) {
            return Err("The Arcanum's ward keeps familiars out until a quarter of the room is in order.");
        }
        Ok(at)
    }

    /// Why G would post no familiar where it is aimed, if it wouldn't.
    pub fn post_refused(&self) -> Option<&'static str> {
        self.post_spot().err()
    }

    /// Post the familiar riding longest (of `role`, if given) at the floor aimed at.
    fn post_riding(&mut self, role: Option<Role>, audio: &mut Audio) {
        let Some(i) = self.longest_riding(role) else {
            let msg = if self.familiars.is_empty() {
                "Familiars are learned in the Grimoire ([grimoire])."
            } else {
                "No familiar is riding with you — [post] at a perch takes one back."
            };
            self.hint = Some((msg.into(), 2.5));
            return;
        };
        let at = match self.post_spot() {
            Ok(at) => at,
            Err(why) => {
                self.hint = Some((why.into(), 2.5));
                audio.play(Sfx::Nope, 0.3);
                return;
            }
        };
        self.post_familiar(i, at);
        audio.play_pitched(Sfx::Unfold, 0.3, self.familiars[i].voice(i));
    }

    /// Post familiar `i` at `at` (a free spot on a floor).
    pub(super) fn post_familiar(&mut self, i: usize, at: Vec3) {
        // The chooser's trial post there has its walks already.
        let field = match self.trial.take() {
            Some(t) if t.at == at => t.field,
            _ => {
                let mut field = self.nav.field();
                self.nav.fill(&mut field, at);
                field
            }
        };
        let level = self.lib.world.level_at(at);
        let f = &mut self.familiars[i];
        f.post = Some(Post { at, level, field });
        f.rest = 0.0;
        f.idle = 0.0;
        self.set_course(i, Task::Home);
    }

    /// Familiar `i` leaves its post for the shoulder, setting down what it carries.
    pub(super) fn recall(&mut self, i: usize) {
        let carry = std::mem::take(&mut self.familiars[i].carry);
        let from = self.familiars[i].pos;
        self.set_down(&carry, from);
        let f = &mut self.familiars[i];
        f.post = None;
        f.task = Task::Idle;
        f.path.clear();
        f.riding_since = self.time;
        f.ride = None;
    }

    /// Familiar `i` has had nothing to do for a while: it folds up at its post and
    /// unfolds on the shoulder, riding until it is posted again.
    fn fold_home(&mut self, i: usize) {
        self.fold_to_shoulder(i);
        let msg = format!(
            "A {} found nothing to do and came back to you ([post] posts it).",
            self.familiars[i].role.name()
        );
        self.hint = Some((msg, 3.0));
    }

    /// Familiar `i` folds up where it is (in a burst of its light) and unfolds on the
    /// shoulder, setting down what it carries.
    fn fold_to_shoulder(&mut self, i: usize) {
        let (role, at) = (self.familiars[i].role, self.familiars[i].pos);
        self.burst(at, 14, role.light(), 0.8);
        self.recall(i);
        self.familiars[i].pos = self.player.eye() + self.player.right() * 0.5;
    }

    /// Every familiar at its post comes home to the shoulder at once (a recall
    /// bell): how many came.
    pub(super) fn recall_all(&mut self) -> usize {
        let posted: Vec<usize> = (0..self.familiars.len())
            .filter(|&i| self.familiars[i].post.is_some())
            .collect();
        for &i in &posted {
            self.fold_to_shoulder(i);
        }
        posted.len()
    }

    /// The floor where the crosshair points, within reach, as a free spot a familiar
    /// can be posted at (one a walk away, past no closed gate); none behind a posted
    /// familiar aimed at (G there takes it back).
    fn aimed_floor(&self) -> Option<Vec3> {
        if let Aim::Familiar(_) = self.aim {
            return None;
        }
        let o = self.player.eye();
        let d = self.player.forward();
        let t = match self.aim {
            Aim::Loose { dist, .. } => dist,
            _ => self.lib.world.ray(o, d, 12.0, Stops::SIGHT),
        };
        if !t.is_finite() || t > 12.0 {
            return None;
        }
        let p = o + d * t;
        let floor = self.lib.world.ground(Vec2::new(p.x, p.z), p.y + 0.05)?;
        let at = self.nav.standable_near(Vec3::new(p.x, floor, p.z));
        (self.nav.open_at(at) && at.distance(Vec3::new(p.x, floor, p.z)) < 2.0).then_some(at)
    }

    /// The familiar the crosshair points at (its crane or its perch), within reach.
    pub(super) fn aimed_familiar(&self, o: Vec3, d: Vec3, max_t: f32) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, f) in self.familiars.iter().enumerate() {
            let Some(post) = &f.post else { continue };
            // The crane, and three points up the perch.
            let perch = [0.3, 0.75, 1.2].map(|h| (post.at + Vec3::Y * h, 0.25));
            for (p, r) in std::iter::once((f.pos, 0.35)).chain(perch) {
                let t = (p - o).dot(d);
                if t > 0.0 && t < max_t && (o + d * t).distance(p) < r && best.is_none_or(|(_, bt)| t < bt) {
                    best = Some((i, t));
                }
            }
        }
        best
    }

    /// Keep `reach` to what is being looked at: the familiar being chosen, at the floor
    /// aimed at, or the posted one aimed at. It is found over a few frames (`Finding`):
    /// again when what is looked at changes or the spot aimed at moves, and every
    /// `REFRESH` seconds, what was found last shown meanwhile.
    pub(super) fn update_reach(&mut self) {
        let want = match (self.posting, self.aim) {
            (Some(p), _) if p.open => self.post_spot().ok().map(|at| (p.choice, None, at)),
            (_, Aim::Familiar(i)) => {
                let f = &self.familiars[i];
                f.post.as_ref().map(|post| (f.role, Some(i), post.at))
            }
            _ => None,
        };
        let Some((role, of, at)) = want else {
            self.reach = None;
            self.finding = None;
            return;
        };
        let same = |r: &Reach| r.role == role && r.of == of && r.at.distance(at) < MOVED;
        if self.reach.as_ref().is_some_and(|r| !same(r)) {
            self.reach = None;
        }
        if self.finding.as_ref().is_some_and(|f| !same(&f.reach)) {
            self.finding = None;
        }
        if self.finding.is_none() && self.reach.as_ref().is_none_or(|r| self.time - r.when >= REFRESH) {
            // Found again where it was (its trial post's walks kept).
            let at = self.reach.as_ref().map_or(at, |r| r.at);
            self.finding = Some(self.begin_finding(role, of, at));
        }
        let Some(mut f) = self.finding.take() else { return };
        let post = match of {
            Some(i) => self.familiars[i].post.as_ref(),
            None => self.trial.as_ref(),
        };
        let Some(post) = post else { return };
        if self.find(&mut f, post, BUDGET) {
            self.reach = Some(f.reach);
        } else {
            self.finding = Some(f);
        }
    }

    /// Whether a reach is being found (`Finding`), none to show yet.
    pub fn reach_pending(&self) -> bool {
        self.finding.is_some() && self.reach.is_none()
    }

    /// Set out to find what a familiar of `role` does posted at `at` (familiar `of`'s
    /// post, or a trial post there, whose walks are found again only when the spot
    /// moves): the loose books lying in its reach, nearest first.
    fn begin_finding(&mut self, role: Role, of: Option<usize>, at: Vec3) -> Finding {
        let level = self.lib.world.level_at(at);
        if of.is_none() {
            let mut trial = match self.trial.take() {
                Some(t) if t.at == at => t,
                _ => Post {
                    at,
                    level,
                    field: self.nav.field(),
                },
            };
            // Filled again if a gate has opened since (else it costs nothing), as a
            // posted familiar's are each frame.
            self.nav.fill(&mut trial.field, at);
            self.trial = Some(trial);
        }
        let radius = WINGS[self.level(Upg::Wings) as usize].2;
        let mut near = self.loose.near(level, Vec2::new(at.x, at.z), radius, |_| true);
        let d = |b: u32| self.loose.pose(b).0.distance_squared(at);
        near.sort_by(|&a, &b| d(a).total_cmp(&d(b)));
        let reach = Reach {
            role,
            at,
            level,
            radius,
            lying: near.len(),
            takes: Vec::new(),
            faces: Vec::new(),
            goals: Vec::new(),
            of,
            when: self.time,
        };
        Finding { reach, near, next: 0 }
    }

    /// Go on finding `f` at `post`, `budget` books more: whether it is found (a
    /// shelver's case sides last).
    fn find(&self, f: &mut Finding, post: &Post, budget: usize) -> bool {
        let end = f.near.len().min(f.next.saturating_add(budget));
        let r = &mut f.reach;
        // Not those gone since they were gathered (taken, scooped, thrown).
        for &b in f.near[f.next..end].iter().filter(|&&b| self.loose.is_resting(b)) {
            match r.role {
                Role::Shelver if self.shelver_files(post, b) => r.takes.push(b),
                Role::Courier => {
                    let Some(goal) = self.courier_goal(post, b) else {
                        continue;
                    };
                    r.takes.push(b);
                    match r.goals.iter_mut().find(|g| g.0 == goal) {
                        Some(g) => g.1 += 1,
                        None => r.goals.push((goal, 1, self.goal_name(goal))),
                    }
                }
                Role::Shelver => {}
            }
        }
        f.next = end;
        if f.next < f.near.len() {
            return false;
        }
        if r.role == Role::Shelver {
            r.faces = self.faces_in_walk(post, WINGS[self.level(Upg::Wings) as usize].3);
        }
        true
    }

    /// What a familiar of `role` would do posted at `at`, found at once.
    #[cfg(test)]
    pub(super) fn reach_at(&mut self, role: Role, at: Vec3) -> Reach {
        let mut f = self.begin_finding(role, None, at);
        self.find(&mut f, self.trial.as_ref().expect("a trial post"), usize::MAX);
        f.reach
    }

    /// The case sides a shelver at `post` files to: in an open department, past no
    /// ward, the place before the first, middle or last of its slots within a `walk`
    /// of the post (as `shelver_files` has it for a book).
    fn faces_in_walk(&self, post: &Post, walk: f32) -> Vec<u32> {
        (0..self.lib.faces.len() as u32)
            .filter(|&f| {
                let face = &self.lib.faces[f as usize];
                let books = self.cases.books(f as usize);
                if books.is_empty()
                    || !self.dept_open(self.lib.dept_of(face.category))
                    || self.quieted(Magic::Familiars, face.center)
                {
                    return false;
                }
                [books[0], books[books.len() / 2], books[books.len() - 1]]
                    .into_iter()
                    .any(|b| self.nav.distance(&post.field, post.at, self.approach(b)) <= walk)
            })
            .collect()
    }

    /// What to call a courier's goal: the shelver posted there, the Arcanum's door,
    /// or the room it is in.
    fn goal_name(&self, goal: Vec3) -> String {
        let shelver =
            (self.familiars.iter()).any(|f| f.role == Role::Shelver && f.post.as_ref().is_some_and(|p| p.at == goal));
        if shelver {
            "a shelver".into()
        } else if goal == self.threshold {
            "the Arcanum's door".into()
        } else {
            match self.lib.room_at(goal) {
                Some(d) => self.lib.catalog.departments[d].name.clone(),
                None => "its room".into(),
            }
        }
    }

    /// What posted familiar `i` is doing, in a few words.
    pub fn familiar_doing(&self, i: usize) -> String {
        let f = &self.familiars[i];
        let n = f.carry.len();
        let books = |n: usize| {
            if n == 1 {
                "1 book".to_string()
            } else {
                format!("{n} books")
            }
        };
        match f.task {
            Task::Fetch { .. } => "off to fetch books".into(),
            Task::Deliver(goal) => format!("carrying {} to {}", books(n), self.goal_name(goal)),
            Task::File => format!("filing {}", books(n)),
            Task::Home => "flying back to its post".into(),
            Task::Idle if f.idle >= 10.0 => {
                let left = (IDLE_HOME - f.idle).max(0.0) as u32;
                format!("idle · back to you in {}:{:02}", left / 60, left % 60)
            }
            Task::Idle => "at its post".into(),
        }
    }

    /// Books leave a familiar's grasp at `from` and drop as a little loose pile.
    fn set_down(&mut self, books: &[u32], from: Vec3) {
        for (k, &b) in books.iter().enumerate() {
            self.state[b as usize] = BookState::Loose;
            let mut j = || self.rng.gen_range(-1.0..1.0f32);
            let vel = Vec3::new(j(), 0.0, j()) * 0.6;
            let spin = Vec3::new(j(), j(), j()) * 3.0;
            self.loose
                .throw(b, from, vel, self.rot[b as usize], spin, k as f32 * 0.05);
        }
    }

    /// The way from `from` to `to` over walking `field` (a familiar's post's, or the
    /// hub's): back along the field toward its source until the way to `to` branches
    /// off, then out to `to`, at flying height and straightened where the line is
    /// clear. Points in reverse (the next last), ending at `to` itself; `None` if the
    /// field doesn't reach one of the ends.
    pub(super) fn plan(&self, field: &Field, from: Vec3, to: Vec3) -> Option<Vec<Vec3>> {
        let key = |p: Vec3| {
            (
                (p.x * 4.0).round() as i32,
                (p.y * 2.0).round() as i32,
                (p.z * 4.0).round() as i32,
            )
        };
        let floor_of = |p: Vec3| self.lib.world.ground(Vec2::new(p.x, p.z), p.y + 0.3).unwrap_or(p.y);
        let back = (self.nav).way_back(field, Vec3::new(from.x, floor_of(from), from.z))?;
        let out = (self.nav).way_back(field, Vec3::new(to.x, floor_of(to), to.z))?;
        // Both ways end at the field's source cell, so they meet.
        let on_out: HashMap<_, usize> = out.iter().enumerate().map(|(k, &p)| (key(p), k)).collect();
        let mut way = vec![from];
        for p in back {
            if let Some(&k) = on_out.get(&key(p)) {
                way.extend(out[..=k].iter().rev().map(|&q| q + Vec3::Y * FLY_H));
                break;
            }
            way.push(p + Vec3::Y * FLY_H);
        }
        way.push(to);
        // Straighten: from each point kept, skip ahead while the line stays clear.
        let mut kept = Vec::new();
        let mut k = 0;
        while k + 1 < way.len() {
            let mut j = k + 1;
            while j + 1 < way.len() && self.flight_clear(way[k], way[j + 1]) {
                j += 1;
            }
            kept.push(way[j]);
            k = j;
        }
        kept.reverse();
        Some(kept)
    }

    /// Nothing a crane would hit lies between `a` and `b`: nothing that stops sight
    /// (walls, cases) or bodies (railings, chairs).
    fn flight_clear(&self, a: Vec3, b: Vec3) -> bool {
        let w = &self.lib.world;
        w.clear(a, b, Stops::SIGHT) && w.clear(a, b, Stops::BODIES)
    }

    /// Where a courier at `post` would take book `b`: the post of a shelver that can
    /// file it, else its room's drop spot; `None` if its department is still veiled,
    /// the way there is closed, the book is already there (by that shelver, or
    /// anywhere in its room), or it is a folio, too heavy to lift.
    fn courier_goal(&self, post: &Post, b: u32) -> Option<Vec3> {
        let dept = self.lib.dept_of_book(b);
        if !self.dept_open(dept) || self.lib.is_folio(b) || self.quieted(Magic::Familiars, self.loose.pose(b).0) {
            return None;
        }
        let file_reach = WINGS[self.level(Upg::Wings) as usize].3;
        let approach = self.approach(b);
        // No shelver files behind the Arcanum's ward.
        let warded = self.quieted(Magic::Familiars, approach);
        let shelver = (self.familiars.iter())
            .filter(|f| f.role == Role::Shelver && !warded)
            .filter_map(|f| f.post.as_ref())
            .map(|p| (self.nav.distance(&p.field, p.at, approach), p.at))
            .filter(|&(d, _)| d <= file_reach)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let at = self.loose.pose(b).0;
        let near = |p: Vec3, r: f32| Vec2::new(p.x - at.x, p.z - at.z).length() <= r && (p.y - at.y).abs() < 1.0;
        let drop = self.lib.rooms[dept].drop;
        let (goal, there) = match shelver {
            Some((_, post)) => (post, near(post, SETTLED)),
            // The Arcanum's ward keeps familiars out: its books wait at its door.
            None if self.quieted(Magic::Familiars, drop) => {
                let door = self.threshold;
                (door, near(door, 2.5))
            }
            None => (drop, self.lib.room_at(at) == Some(dept)),
        };
        let open = self.nav.distance(&post.field, post.at, goal).is_finite();
        (!there && open).then_some(goal)
    }

    /// Whether a shelver at `post` can file book `b`: its department is open, its slot
    /// a short walk from the post, and it is no folio (too heavy to lift).
    fn shelver_files(&self, post: &Post, b: u32) -> bool {
        let file_reach = WINGS[self.level(Upg::Wings) as usize].3;
        !self.lib.is_folio(b)
            && !self.quieted(Magic::Familiars, self.loose.pose(b).0)
            && !self.quieted(Magic::Familiars, self.lib.books[b as usize].slot_pos)
            && self.dept_open(self.lib.dept_of_book(b))
            && self.nav.distance(&post.field, post.at, self.approach(b)) <= file_reach
    }

    /// Work for familiar `i` at its post: the books nearest the post it can take.
    fn find_work(&mut self, i: usize) -> Option<Task> {
        let reach = WINGS[self.level(Upg::Wings) as usize].2;
        let post = self.familiars[i].post.as_ref()?;
        let (lv, at) = (post.level, Vec2::new(post.at.x, post.at.z));
        let mut near = self.loose.near(lv, at, reach, |_| true);
        near.sort_by(|&a, &b| {
            let d = |x: u32| self.loose.pose(x).0.distance_squared(post.at);
            d(a).total_cmp(&d(b))
        });
        let post = self.familiars[i].post.as_ref()?;
        for b in near {
            let p = self.loose.pose(b).0;
            match self.familiars[i].role {
                Role::Shelver if self.shelver_files(post, b) => return Some(Task::Fetch { at: p, goal: p }),
                Role::Courier => {
                    if let Some(goal) = self.courier_goal(post, b) {
                        return Some(Task::Fetch { at: p, goal });
                    }
                }
                Role::Shelver => {}
            }
        }
        None
    }

    /// On arriving at `at`: take what it came for from the books there.
    fn take_up(&mut self, i: usize, at: Vec3, goal: Vec3) {
        let (_, cap, ..) = WINGS[self.level(Upg::Wings) as usize];
        let Some(post) = self.familiars[i].post.as_ref() else {
            return;
        };
        let (lv, spot) = (post.level, Vec2::new(at.x, at.z));
        let wanted: Vec<u32> = (self.loose.near(lv, spot, GRASP, |_| true).into_iter())
            .filter(|&b| match self.familiars[i].role {
                Role::Shelver => self.shelver_files(post, b),
                Role::Courier => self.courier_goal(post, b) == Some(goal),
            })
            .collect();
        let books = self.loose.gather(lv, spot, GRASP, cap, |b| wanted.contains(&b));
        for &b in &books {
            self.state[b as usize] = BookState::Carried;
        }
        let f = &mut self.familiars[i];
        f.carry = books;
        // Visit slots in shelf order.
        f.carry.sort();
    }

    pub(super) fn update_familiars(&mut self, dt: f32) {
        let (speed, ..) = WINGS[self.level(Upg::Wings) as usize];
        // A gate may have opened since a post's field was filled.
        for f in &mut self.familiars {
            if let Some(post) = &mut f.post {
                self.nav.fill(&mut post.field, post.at);
            }
        }
        let eye = self.player.eye();
        let (right, fwd) = (self.player.right(), self.player.forward());
        // The body's frame: its yaw, from the eye.
        let body = Quat::from_rotation_y(-self.player.yaw);
        let mut riders = 0;
        for i in 0..self.familiars.len() {
            self.familiars[i].phase += dt * 9.0;
            if self.familiars[i].post.is_none() {
                // Riding: bob along beside the shoulder, out of the way of the view. It
                // eases toward its place in the body's frame, not the world's, so it
                // turns and walks with the body (eased in the world's, a quick turn
                // left it behind, swinging across the view).
                let f = &mut self.familiars[i];
                let side = if riders % 2 == 0 { 1.0 } else { -1.0 };
                let slot = right * side * (0.55 + 0.2 * (riders / 2) as f32) - fwd * 0.25 + Vec3::Y * 0.12;
                let bob = Vec3::Y * libm::sinf(f.phase * 0.25) * 0.04;
                let ride = f.ride.get_or_insert(body.inverse() * (f.pos - eye));
                *ride = ride.lerp(body.inverse() * (slot + bob), 1.0 - libm::expf(-dt * 8.0));
                f.pos = eye + body * *ride;
                f.vel = Vec3::ZERO;
                riders += 1;
                continue;
            }
            if self.familiars[i].rest > 0.0 {
                self.familiars[i].rest -= dt;
                if self.familiars[i].task == Task::Idle && self.familiars[i].rest <= 0.0 {
                    match self.find_work(i) {
                        Some(task) => {
                            self.familiars[i].idle = 0.0;
                            self.set_course(i, task);
                        }
                        None => {
                            self.familiars[i].rest = 1.0;
                            self.familiars[i].idle += 1.0;
                            if self.familiars[i].idle >= IDLE_HOME {
                                self.fold_home(i);
                            }
                        }
                    }
                }
                self.carry_dangle(i);
                continue;
            }
            // Fly along the path. A point is passed once reached, or a little before
            // when the way on to the next is clear (so corners are cut only in the open).
            // Slower into the Weatherhouse's draught.
            let gust = (self.familiars[i].path.last()).map_or(1.0, |&n| {
                let f = &self.familiars[i];
                self.headwind(f.pos, n - f.pos)
            });
            let world = &self.lib.world;
            let f = &mut self.familiars[i];
            if let Some(&next) = f.path.last() {
                let to = next - f.pos;
                let last = f.path.len() == 1;
                let slow = if last { (to.length() / 0.8).min(1.0) } else { 1.0 };
                let desired = to.normalize_or_zero() * speed * gust * slow.max(0.15);
                f.vel = f.vel.lerp(desired, 1.0 - libm::expf(-dt * 10.0));
                f.pos += f.vel * dt;
                let d = f.pos.distance(next);
                let after = f.path.len().checked_sub(2).map(|k| f.path[k]);
                let clear = |a: Vec3| world.clear(f.pos, a, Stops::SIGHT) && world.clear(f.pos, a, Stops::BODIES);
                if d < ARRIVE || (d < 0.6 && after.is_some_and(clear)) {
                    f.path.pop();
                }
                self.carry_dangle(i);
                continue;
            }
            self.arrive(i);
            self.carry_dangle(i);
        }
        self.animate_familiars(dt);
    }

    /// Ease how each familiar is drawn toward what it is doing (drawing only).
    fn animate_familiars(&mut self, dt: f32) {
        let (speed, ..) = WINGS[self.level(Upg::Wings) as usize];
        let player = (self.player.eye(), self.player.yaw);
        for (i, f) in self.familiars.iter_mut().enumerate() {
            f.animate(i, dt, speed, player, self.time);
        }
    }

    /// Set familiar `i` off on `task`, planning its path.
    fn set_course(&mut self, i: usize, task: Task) {
        let Some(post) = self.familiars[i].post.as_ref() else {
            return;
        };
        let from = self.familiars[i].pos;
        let to = match task {
            Task::Fetch { at, .. } => at + Vec3::Y * 0.45,
            Task::Deliver(at) => at + Vec3::Y * 1.0,
            Task::File => {
                // A little further out than the book lines up.
                let b = self.familiars[i].carry[0];
                let f = &self.lib.faces[self.lib.books[b as usize].face as usize];
                self.lib.slot_front(b) + f.normal * 0.15 + Vec3::Y * 0.1
            }
            Task::Home => post.at + Vec3::Y * PERCH_H,
            Task::Idle => from,
        };
        match self.plan(&post.field, from, to) {
            Some(path) => {
                let f = &mut self.familiars[i];
                f.task = task;
                f.path = path;
            }
            // Somewhere its post's walks don't reach: give up and go home, or if even
            // home is out of reach, fold up and reappear on the perch.
            None if task == Task::Home => self.familiars[i].perch(),
            None => {
                let carry = std::mem::take(&mut self.familiars[i].carry);
                self.set_down(&carry, from);
                self.set_course(i, Task::Home);
            }
        }
    }

    /// Familiar `i` has reached the end of its path: do what it came to do. It stops
    /// there, so it sets off on the next leg from still (carried on, its speed would
    /// swing it off a line that may pass close by a case).
    fn arrive(&mut self, i: usize) {
        self.familiars[i].vel = Vec3::ZERO;
        match self.familiars[i].task {
            Task::Fetch { at, goal } => {
                self.take_up(i, at, goal);
                let f = &self.familiars[i];
                let next = match (f.carry.is_empty(), f.role) {
                    (true, _) => Task::Home,
                    (false, Role::Shelver) => Task::File,
                    (false, Role::Courier) => Task::Deliver(goal),
                };
                self.familiars[i].rest = 0.2;
                self.set_course(i, next);
            }
            Task::Deliver(at) => {
                let carry = std::mem::take(&mut self.familiars[i].carry);
                #[cfg(test)]
                {
                    self.familiars[i].delivered += carry.len() as u32;
                }
                // Beside the goal, so a pile there grows rather than buries the perch.
                let jitter = Vec3::new(self.rng.gen_range(-0.4..0.4), 0.0, self.rng.gen_range(-0.4..0.4));
                self.set_down(&carry, at + Vec3::Y * 0.9 + jitter);
                self.familiars[i].rest = 0.3;
                self.set_course(i, Task::Home);
            }
            Task::File => {
                let b = self.familiars[i].carry.remove(0);
                self.state[b as usize] = BookState::Filing;
                self.start_flight(b, Dest::Shelf, 0.35, 0.0);
                self.familiars[i].rest = 0.15;
                let next = if self.familiars[i].carry.is_empty() {
                    Task::Home
                } else {
                    Task::File
                };
                self.set_course(i, next);
            }
            Task::Home => {
                let f = &mut self.familiars[i];
                f.task = Task::Idle;
                f.vel = Vec3::ZERO;
                f.rest = 0.4;
            }
            Task::Idle => self.familiars[i].rest = 0.5,
        }
    }

    /// Carried books dangle beneath familiar `i`.
    fn carry_dangle(&mut self, i: usize) {
        let f = &self.familiars[i];
        for (k, &b) in f.carry.iter().enumerate() {
            let sway = libm::sinf(f.phase * 0.5 + k as f32) * 0.1;
            self.pos[b as usize] = f.pos - Vec3::Y * (0.18 + k as f32 * 0.05);
            self.rot[b as usize] =
                Quat::from_rotation_y(f.phase * 0.05 + k as f32) * Quat::from_rotation_z(PI * 0.5 + sway);
        }
    }

    /// The familiars' light (where, how far, its colour, how bright): each at its post a
    /// lamp of its role's colour; those riding share one soft light, however many ride
    /// (each its own lamp, half a metre from the eye, they washed out whatever the eye
    /// came up to, a plan on a wall or a sign).
    pub(super) fn familiar_lights(&self) -> Vec<(Vec3, f32, [f32; 3], f32)> {
        let mut lights = Vec::new();
        let (mut at, mut colour, mut riding) = (Vec3::ZERO, Vec3::ZERO, 0.0);
        for f in &self.familiars {
            if f.post.is_some() {
                lights.push((f.pos, LAMP.0, f.role.light(), LAMP.1));
            } else {
                at += f.pos;
                colour += Vec3::from(f.role.light());
                riding += 1.0;
            }
        }
        if riding > 0.0 {
            lights.push((at / riding, LAMP.0, (colour / riding).into(), RIDERS_GLOW));
        }
        lights
    }

    /// What `reach` shows in the world, in the familiar's colour: the ring round its
    /// post it takes books from, a mote over each book it would take, and the case
    /// sides a shelver files to traced up their sides and along their tops.
    pub(super) fn draw_reach(&self, out: &mut Vec<Inst>) {
        let Some(r) = &self.reach else { return };
        let c = r.role.light();
        self.floor_ring(out, r.at, r.level, r.radius, c, 1.2);
        let pulse = 0.75 + 0.25 * libm::sinf(self.time * 3.0);
        for &b in r.takes.iter().filter(|&&b| self.loose.is_resting(b)).take(MARKED) {
            out.push(Inst::new(
                self.loose.pose(b).0 + Vec3::Y * 0.12,
                Quat::IDENTITY,
                Vec3::splat(0.022),
                kind::EMISSIVE,
                [c[0], c[1], c[2], 1.1 * pulse],
                0,
            ));
        }
        let (w, h) = (UNIT_W * 0.5 - 0.02, UNIT_H);
        for &f in &r.faces {
            let face = &self.lib.faces[f as usize];
            let front = face.center + face.normal * 0.03;
            let mut line = |at: Vec3, size: Vec3| {
                out.push(Inst::new(
                    at,
                    face.rot(),
                    size,
                    kind::EMISSIVE,
                    [c[0], c[1], c[2], 0.6],
                    0,
                ));
            };
            for x in [-w, w] {
                line(front + face.right * x + Vec3::Y * h * 0.5, Vec3::new(0.012, h, 0.012));
            }
            line(front + Vec3::Y * h, Vec3::new(2.0 * w, 0.012, 0.012));
        }
    }

    /// The familiars (folded-paper birds with a soft glow inside, in their role's
    /// colour) and the perches they are posted at.
    pub(super) fn draw_familiars(&self, out: &mut Vec<Inst>) {
        let mut nth = [0; 2];
        for f in &self.familiars {
            let l = &f.look;
            let (fold, _) = f.role.fold();
            let c = f.role.light();
            let mut at = f.pos;
            if let Some(post) = &f.post {
                self.draw_perch(out, post.at, c);
                at = at.lerp(post.at + Vec3::Y * (TRAY + fold.keel() * l.size), l.settled);
            }
            // The body lifts as the wings beat down.
            at.y -= l.flap * l.size * 0.012 * stroke(l.phase - 0.15);
            let s = stroke(l.phase);
            let papers = f.role.papers();
            let k = &mut nth[f.role as usize];
            let bird = Crane {
                fold,
                at,
                rot: Quat::from_rotation_y(-l.heading) * Quat::from_rotation_x(l.pitch) * Quat::from_rotation_z(l.bank),
                size: l.size,
                // The outer half of each wing lags the inner a little, so the wing
                // bends through the beat.
                raise: l.raise + l.flap * (0.12 + 0.6 * s),
                wrist: l.wrist + l.flap * 0.45 * (stroke(l.phase - 0.1) - s),
                paper: papers[*k % papers.len()],
                glow: [c[0], c[1], c[2], 0.15],
            };
            *k += 1;
            out.extend(bird.parts());
        }
    }

    /// A post's perch: a brass stand on a stepped foot with a tray on top for its bird
    /// to sit in, and a gem of its role's colour turning slowly over it.
    fn draw_perch(&self, out: &mut Vec<Inst>, at: Vec3, light: [f32; 3]) {
        let brass = [0.72, 0.5, 0.2, 1.0];
        let mut part = |p: Vec3, size: Vec3, turn: f32| {
            out.push(Inst::new(
                at + p,
                Quat::from_rotation_y(turn),
                size,
                kind::METAL,
                brass,
                0,
            ));
        };
        part(Vec3::Y * 0.015, Vec3::new(0.26, 0.03, 0.26), 0.0);
        part(Vec3::Y * 0.045, Vec3::new(0.17, 0.03, 0.17), FRAC_PI_4);
        // The stem, up into the tray (to its top, the two tops flickered in turn).
        let top = TRAY - 0.008;
        part(Vec3::Y * (top + 0.06) * 0.5, Vec3::new(0.026, top - 0.06, 0.026), 0.0);
        for y in [0.33, TRAY - 0.04] {
            part(Vec3::Y * y, Vec3::new(0.05, 0.035, 0.05), FRAC_PI_4);
        }
        // The tray, and its rim.
        part(Vec3::Y * (TRAY - 0.008), Vec3::new(0.17, 0.016, 0.17), 0.0);
        for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let size = if dx == 0.0 {
                Vec3::new(0.172, 0.03, 0.012)
            } else {
                Vec3::new(0.012, 0.03, 0.148)
            };
            part(Vec3::new(dx * 0.08, TRAY + 0.007, dz * 0.08), size, 0.0);
        }
        let t = self.time;
        let spin = Quat::from_rotation_y(t * 0.8) * Quat::from_rotation_x(FRAC_PI_4) * Quat::from_rotation_z(FRAC_PI_4);
        out.push(Inst::new(
            at + Vec3::Y * (TRAY + 0.36 + 0.02 * libm::sinf(t * 1.3)),
            spin,
            Vec3::splat(0.035),
            kind::EMISSIVE,
            [light[0], light[1], light[2], 0.8],
            0,
        ));
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::world::SLAB;

    /// How far past a corner a crane's centre may brush.
    const BRUSH: f32 = 0.03;

    /// Run the game headless for `secs`, checking every frame that no posted familiar
    /// is inside a wall, a case or a floor (more than `BRUSH`: momentum may carry a
    /// crane's centre a little past a corner its path clears). Riding ones glide to
    /// the shoulder straight, in the body's frame; G takes one back only in plain
    /// sight.
    fn run(g: &mut Game, secs: f32) {
        let mut audio = Audio::silent();
        let walls: Vec<(Vec3, Vec3)> = (g.lib.world.solids().iter())
            .filter(|s| s.stops.has(Stops::SIGHT) && s.stops.has(Stops::BODIES))
            .map(|s| (s.min, s.max))
            .collect();
        let floors: Vec<(Vec3, Vec3)> = (g.lib.world.slabs.iter())
            .map(|s| {
                let y = g.lib.world.levels[s.level].y;
                (Vec3::new(s.min.x, y - SLAB, s.min.y), Vec3::new(s.max.x, y, s.max.y))
            })
            .collect();
        for frame in 0..(secs * 60.0) as usize {
            g.update(1.0 / 60.0, &Input::default(), &mut audio, false);
            for (i, f) in g.familiars.iter().enumerate().filter(|(_, f)| f.post.is_some()) {
                let inside = |&(mn, mx): &(Vec3, Vec3)| {
                    let (mn, mx) = (mn + Vec3::splat(BRUSH), mx - Vec3::splat(BRUSH));
                    f.pos.cmpgt(mn).all() && f.pos.cmplt(mx).all()
                };
                assert!(
                    !walls.iter().any(inside) && !floors.iter().any(inside),
                    "frame {frame}: familiar {i} inside something at {}, flying {:?}",
                    f.pos,
                    f.path
                );
            }
        }
    }

    /// Take every resting book within 6 m of `at` but those in `keep` off the floor
    /// (marked shelved), so a familiar there works on just those.
    fn clear_round(g: &mut Game, at: Vec3, keep: &[u32]) {
        let others: Vec<u32> = (0..g.lib.books.len() as u32)
            .filter(|&b| g.loose.is_resting(b) && g.loose.pose(b).0.distance(at) < 6.0 && !keep.contains(&b))
            .collect();
        g.loose.take(&others);
        for &b in &others {
            g.state[b as usize] = BookState::Shelved;
        }
    }

    /// The resting books whose slots are in the corner of an Alchemical Wing alcove,
    /// on the first face that has any: those that can't be reached straight on.
    pub(in crate::game) fn corner_books(g: &Game) -> Vec<u32> {
        let blocked = |b: u32| {
            let info = &g.lib.books[b as usize];
            let face = &g.lib.faces[info.face as usize];
            let out = (face.center - info.slot_pos).dot(face.normal) + crate::library::SLOT_FRONT;
            let straight = info.slot_pos + face.normal * out;
            !g.lib.world.clear(straight + face.normal * 0.5, straight, Stops::BOOKS)
        };
        let all = 0..g.lib.books.len() as u32;
        let first = (all.clone())
            .find(|&b| g.lib.dept_of_book(b) == 1 && blocked(b))
            .expect("a corner");
        let face = g.lib.books[first as usize].face;
        all.filter(|&b| g.lib.books[b as usize].face == face && blocked(b) && g.loose.is_resting(b))
            .collect()
    }

    /// Toss `books` (taken from wherever they lie) to land round `at`.
    fn drop_round(g: &mut Game, books: &[u32], at: Vec3) {
        g.loose.take(books);
        for (k, &b) in books.iter().enumerate() {
            let a = k as f32 * 2.4;
            let p = at + Vec3::new(libm::cosf(a), 0.0, libm::sinf(a)) * 0.5 + Vec3::Y * 0.8;
            g.loose.throw(b, p, Vec3::ZERO, Quat::IDENTITY, Vec3::ZERO, 0.0);
        }
    }

    /// A shelver posted at a category's cases files the books of it lying near its
    /// post, and leaves alone those whose shelves are far away.
    #[test]
    fn a_shelver_files_what_lies_near_it() {
        // At the slowest wings and the fastest.
        for wings in [0, 2] {
            let mut g = Game::new(Layout::Hall);
            g.upg[upg_index(Upg::Wings)] = wings;
            let cat = 0;
            let face = (0..g.lib.faces.len()).find(|&f| g.lib.faces[f].category == cat && g.lib.faces[f].case_idx == 1);
            let face = &g.lib.faces[face.unwrap()];
            let post = g.nav.standable_near(face.center + face.normal * 1.2);
            let ours: Vec<u32> = (0..g.lib.books.len() as u32)
                .filter(|&b| g.lib.category_of_book(b) == cat && g.loose.is_resting(b))
                .take(8)
                .collect();
            // The East Wing's books are far from these cases (and veiled).
            let far: Vec<u32> = (0..g.lib.books.len() as u32)
                .filter(|&b| g.lib.dept_of_book(b) == 1 && g.loose.is_resting(b))
                .take(4)
                .collect();
            drop_round(&mut g, &[ours.clone(), far.clone()].concat(), post);
            g.spawn_familiar(Role::Shelver);
            g.post_familiar(0, post);
            run(&mut g, 40.0);
            let filed = ours
                .iter()
                .filter(|&&b| g.state[b as usize] == BookState::Shelved)
                .count();
            assert_eq!(filed, ours.len(), "{filed} of {} filed", ours.len());
            assert!(far.iter().all(|&b| g.state[b as usize] == BookState::Loose));
        }
    }

    /// A courier posted at the great heap carries the Observatory's books through its
    /// doorway into its room, and those of a category with a shelver to the shelver,
    /// who files them; veiled departments' books stay where they are.
    #[test]
    fn a_courier_carries_books_to_their_room() {
        // At the slowest wings and the fastest.
        for wings in [0, 2] {
            let mut g = Game::new(Layout::Great);
            g.upg[upg_index(Upg::Wings)] = wings;
            let heap = g.nav.standable_near(Vec3::new(0.0, 0.0, 3.2));
            let room = &g.lib.rooms[0];
            let drop = room.drop;
            let n = g.lib.books.len() as u32;
            let dept = |g: &Game, b: u32| g.lib.dept_of_book(b);
            // A shelver at the cases of the room's first category.
            let cat = g.lib.catalog.departments[0].categories.start;
            let face = (0..g.lib.faces.len()).find(|&f| g.lib.faces[f].category == cat && g.lib.faces[f].case_idx == 2);
            let face = &g.lib.faces[face.unwrap()];
            let perch = g.nav.standable_near(face.center + face.normal * 1.2);
            g.spawn_familiar(Role::Shelver);
            g.post_familiar(0, perch);
            let to_shelver: Vec<u32> = (0..n).filter(|&b| g.lib.category_of_book(b) == cat).take(4).collect();
            // Books of the room the shelver can't file (beyond its reach on foot).
            let shelver = g.familiars[0].post.as_ref().unwrap();
            let to_room: Vec<u32> = (0..n)
                .filter(|&b| dept(&g, b) == 0 && !g.shelver_files(shelver, b))
                .take(4)
                .collect();
            let veiled: Vec<u32> = (0..n).filter(|&b| dept(&g, b) == 5).take(4).collect();
            let near_heap = |g: &Game, b: u32| g.loose.pose(b).0.distance(heap) < 4.0;
            drop_round(
                &mut g,
                &[to_shelver.clone(), to_room.clone(), veiled.clone()].concat(),
                heap,
            );
            // Clear everything else from round the post, so the courier has just these.
            clear_round(
                &mut g,
                heap,
                &[to_shelver.clone(), to_room.clone(), veiled.clone()].concat(),
            );
            g.spawn_familiar(Role::Courier);
            g.post_familiar(1, heap);
            run(&mut g, 180.0);
            let shelved = to_shelver
                .iter()
                .filter(|&&b| g.state[b as usize] == BookState::Shelved)
                .count();
            assert_eq!(shelved, to_shelver.len(), "the shelver filed {shelved}");
            for &b in &to_room {
                let p = g.loose.pose(b).0;
                assert!(
                    g.loose.is_resting(b) && p.distance(drop) < 2.5,
                    "book {b} at {p}, the room's drop at {drop}"
                );
            }
            assert!(veiled.iter().all(|&b| near_heap(&g, b)));
        }
    }

    /// A shelver posted at the end case of a row files the books whose slots are on
    /// the back of that case, flying round the end of the row, not through it
    /// (regression: the way out joined from the near side of the case).
    #[test]
    fn a_shelver_flies_round_to_the_back_of_its_case() {
        // At the slowest wings and the fastest.
        for (layout, wings) in Layout::ALL.into_iter().flat_map(|l| [(l, 0), (l, 2)]) {
            let mut g = Game::new(layout);
            g.upg[upg_index(Upg::Wings)] = wings;
            g.open_all_gates();
            let nf = g.lib.faces.len();
            let mut tried = 0;
            let ends: Vec<usize> = (0..nf).filter(|&f| g.lib.faces[f].case_idx == 0).take(4).collect();
            for fi in ends {
                let (fc, fnrm) = (g.lib.faces[fi].center, g.lib.faces[fi].normal);
                let back = (0..nf).find(|&k| {
                    let b = &g.lib.faces[k];
                    b.normal.dot(fnrm) < -0.9 && (b.center - fc).length() < 1.5
                });
                let Some(back) = back else { continue };
                let post = g.nav.standable_near(fc + fnrm * 1.2);
                let books: Vec<u32> = (0..g.lib.books.len() as u32)
                    .filter(|&b| g.lib.books[b as usize].face as usize == back && g.loose.is_resting(b))
                    .step_by(7)
                    .take(4)
                    .collect();
                drop_round(&mut g, &books, post);
                clear_round(&mut g, post, &books);
                let i = g.familiars.len();
                g.spawn_familiar(Role::Shelver);
                g.post_familiar(i, post);
                run(&mut g, 30.0);
                let filed = books
                    .iter()
                    .filter(|&&b| g.state[b as usize] == BookState::Shelved)
                    .count();
                assert_eq!(filed, books.len(), "{layout:?} face {fi} wings {wings}");
                g.recall(i);
                tried += 1;
            }
            assert!(tried >= 2, "{layout:?}: {tried} faces tried");
        }
    }

    /// A shelver posted in an Alchemical Wing alcove files the books whose slots are in
    /// its corner, half behind the end of the back case: they line up close in along
    /// the face (`Library::line_up`), and it hovers out from there, never in the case.
    #[test]
    fn a_shelver_files_into_an_alcoves_corner() {
        let mut g = Game::new(Layout::Great);
        g.open_all_gates();
        let corner = corner_books(&g);
        let face = &g.lib.faces[g.lib.books[corner[0] as usize].face as usize];
        let post = g.nav.standable_near(face.center + face.normal * 1.2);
        let books: Vec<u32> = corner.into_iter().step_by(3).take(5).collect();
        drop_round(&mut g, &books, post);
        clear_round(&mut g, post, &books);
        g.spawn_familiar(Role::Shelver);
        g.post_familiar(0, post);
        run(&mut g, 40.0);
        let filed = books
            .iter()
            .filter(|&&b| g.state[b as usize] == BookState::Shelved)
            .count();
        assert_eq!(filed, books.len(), "{filed} of {} filed", books.len());
    }

    /// A courier posted a little way from its room's drop leaves the pile there alone
    /// (regression: it carried books it had just set down back and forth).
    #[test]
    fn a_courier_leaves_books_already_home() {
        let mut g = Game::new(Layout::Great);
        let drop = g.lib.rooms[0].drop;
        let post = g.nav.standable_near(drop + Vec3::new(0.0, 0.0, -3.2));
        let books: Vec<u32> = (0..g.lib.books.len() as u32)
            .filter(|&b| g.lib.dept_of_book(b) == 0)
            .step_by(13)
            .take(40)
            .collect();
        drop_round(&mut g, &books, drop);
        g.spawn_familiar(Role::Courier);
        g.post_familiar(0, post);
        let mut carried = 0;
        for _ in 0..60 {
            run(&mut g, 1.0);
            carried += g.familiars[0].carry.len();
        }
        assert_eq!(carried, 0);
    }

    /// Turned down in the Grimoire, shelvers fold away, those riding first, and a
    /// posted one sets down what it carries; couriers are left be. Turned back up,
    /// as many ride with you again.
    #[test]
    fn familiars_follow_the_level_in_use() {
        let mut g = Game::new(Layout::Hall);
        let mut audio = Audio::silent();
        g.upg[upg_index(Upg::Shelver)] = 3;
        g.upg[upg_index(Upg::Courier)] = 1;
        g.fit_familiars(Role::Shelver);
        g.fit_familiars(Role::Courier);
        let post = g.nav.standable_near(Vec3::new(0.0, 0.0, 3.5));
        g.post_familiar(1, post);
        let books: Vec<u32> = (0..g.lib.books.len() as u32)
            .filter(|&b| g.loose.is_resting(b))
            .take(3)
            .collect();
        g.loose.take(&books);
        for &b in &books {
            g.state[b as usize] = BookState::Carried;
        }
        g.familiars[1].carry = books.clone();
        let shelvers = |g: &Game| -> Vec<bool> {
            (g.familiars().filter(|&(r, _)| r == Role::Shelver))
                .map(|(_, posted)| posted)
                .collect()
        };
        g.set_in_use(Upg::Shelver, 1, &mut audio);
        assert_eq!(shelvers(&g), vec![true]);
        g.set_in_use(Upg::Shelver, 0, &mut audio);
        assert_eq!(shelvers(&g), Vec::<bool>::new());
        assert!(
            books
                .iter()
                .all(|&b| g.state[b as usize] == BookState::Loose && g.loose.is_flying(b))
        );
        assert_eq!(g.familiars().filter(|&(r, _)| r == Role::Courier).count(), 1);
        g.set_in_use(Upg::Shelver, 3, &mut audio);
        assert_eq!(shelvers(&g), vec![false; 3]);
    }

    /// G at the floor posts the familiar riding longest; G at it takes it back.
    #[test]
    fn g_posts_and_takes_back() {
        let mut g = Game::new(Layout::Hall);
        let mut audio = Audio::silent();
        g.spawn_familiar(Role::Shelver);
        g.spawn_familiar(Role::Courier);
        g.player.pos = Vec3::new(0.0, 0.0, 6.5);
        g.player.yaw = 0.0;
        g.player.pitch = -0.5;
        let g_key = Input {
            post_pressed: true,
            ..Input::default()
        };
        g.update(1.0 / 60.0, &g_key, &mut audio, true);
        let at = g.familiars[0].post.as_ref().expect("posted").at;
        assert!(at.distance(Vec3::new(0.0, 0.0, 3.5)) < 1.0, "posted at {at}");
        assert!(g.familiars[1].post.is_none());
        // Let it settle on its perch, then look at it and take it back.
        run(&mut g, 3.0);
        g.player.pitch = libm::atanf((g.familiars[0].pos.y - g.player.eye().y) / at.distance(g.player.pos));
        g.update(1.0 / 60.0, &Input::default(), &mut audio, true);
        assert_eq!(g.aim, Aim::Familiar(0));
        g.update(1.0 / 60.0, &g_key, &mut audio, true);
        assert!(g.familiars[0].post.is_none());
    }

    /// Riding familiars turn with you: none comes before the eye through sudden turns
    /// (regression: eased toward the shoulder in the world's frame, a quick turn left
    /// them behind, swinging across the view).
    #[test]
    fn riders_turn_with_you() {
        let mut g = Game::new(Layout::Hall);
        let mut audio = Audio::silent();
        for role in [
            Role::Shelver,
            Role::Courier,
            Role::Shelver,
            Role::Courier,
            Role::Shelver,
        ] {
            g.spawn_familiar(role);
        }
        run(&mut g, 2.0);
        for turn in [1.7, -2.6, 3.1, -1.2] {
            g.player.yaw += turn;
            for frame in 0..20 {
                g.update(1.0 / 60.0, &Input::default(), &mut audio, false);
                let (eye, ahead) = (g.player.eye(), g.player.forward());
                for (i, f) in g.familiars.iter().enumerate() {
                    let off = (f.pos - eye).normalize().dot(ahead);
                    assert!(off < 0.0, "turned {turn}, frame {frame}: rider {i} {off} ahead");
                }
            }
        }
    }

    /// Those riding share one soft light, however many ride; each posted one is a lamp.
    #[test]
    fn riders_share_one_light() {
        let mut g = Game::new(Layout::Hall);
        for role in [Role::Shelver, Role::Courier, Role::Shelver, Role::Courier] {
            g.spawn_familiar(role);
        }
        let glows = |g: &Game| -> Vec<f32> { g.familiar_lights().iter().map(|l| l.3).collect() };
        assert_eq!(glows(&g), vec![RIDERS_GLOW]);
        let at = g.nav.standable_near(Vec3::new(0.0, 0.0, 3.5));
        g.post_familiar(0, at);
        assert_eq!(glows(&g), vec![LAMP.1, RIDERS_GLOW]);
    }

    /// G held opens the chooser on the kind riding longest, the view holding still;
    /// leaning the look toward the other kind and letting go posts one of those, and a
    /// tap still posts the one riding longest.
    #[test]
    fn g_held_posts_the_kind_chosen() {
        let mut g = Game::new(Layout::Hall);
        let mut audio = Audio::silent();
        g.spawn_familiar(Role::Shelver);
        g.spawn_familiar(Role::Courier);
        g.spawn_familiar(Role::Shelver);
        g.player.pos = Vec3::new(0.0, 0.0, 6.5);
        g.player.yaw = 0.0;
        g.player.pitch = -0.5;
        let mut frame = |g: &mut Game, input: Input| g.update(1.0 / 60.0, &input, &mut audio, true);
        let held = |look: f32, pressed: bool| Input {
            post_down: true,
            post_pressed: pressed,
            look: Vec2::new(look, 0.0),
            ..Input::default()
        };
        frame(&mut g, held(0.0, true));
        for _ in 0..20 {
            frame(&mut g, held(0.0, false));
        }
        let p = g.posting.expect("held");
        assert!(p.open && p.choice == Role::Shelver, "{p:?}");
        assert!(g.reach.as_ref().is_some_and(|r| r.role == Role::Shelver));
        for _ in 0..10 {
            frame(&mut g, held(0.02, false));
        }
        assert_eq!(g.posting.map(|p| p.choice), Some(Role::Courier));
        assert_eq!(g.player.yaw, 0.0, "the view held still");
        frame(&mut g, Input::default());
        let posted: Vec<bool> = g.familiars().map(|(_, posted)| posted).collect();
        assert_eq!(posted, vec![false, true, false]);
        assert!(g.posting.is_none());
        // A tap: the shelver riding longest.
        frame(
            &mut g,
            Input {
                post_pressed: true,
                ..Input::default()
            },
        );
        let posted: Vec<bool> = g.familiars().map(|(_, posted)| posted).collect();
        assert_eq!(posted, vec![true, true, false]);
    }

    /// What the chooser shows a shelver would file where it is posted is what it files
    /// there; the case sides it shows hold every slot it files to.
    #[test]
    fn a_shelvers_reach_is_what_it_files() {
        let mut g = Game::new(Layout::Hall);
        let cat = 0;
        let face = (0..g.lib.faces.len()).find(|&f| g.lib.faces[f].category == cat && g.lib.faces[f].case_idx == 1);
        let face = &g.lib.faces[face.unwrap()];
        let post = g.nav.standable_near(face.center + face.normal * 1.2);
        let ours: Vec<u32> = (0..g.lib.books.len() as u32)
            .filter(|&b| g.lib.category_of_book(b) == cat && g.loose.is_resting(b))
            .take(8)
            .collect();
        let far: Vec<u32> = (0..g.lib.books.len() as u32)
            .filter(|&b| g.lib.dept_of_book(b) == 1 && g.loose.is_resting(b))
            .take(4)
            .collect();
        drop_round(&mut g, &[ours.clone(), far.clone()].concat(), post);
        clear_round(&mut g, post, &[ours.clone(), far.clone()].concat());
        run(&mut g, 3.0);
        let reach = g.reach_at(Role::Shelver, post);
        let mut takes = reach.takes.clone();
        takes.sort();
        let mut want = ours.clone();
        want.sort();
        assert_eq!(takes, want);
        assert_eq!(reach.lying, ours.len() + far.len());
        for &b in &ours {
            let f = g.lib.books[b as usize].face;
            assert!(reach.faces.contains(&f), "book {b}'s side {f} not shown");
        }
        g.spawn_familiar(Role::Shelver);
        g.post_familiar(0, post);
        run(&mut g, 40.0);
        let filed: Vec<u32> = (ours.iter().chain(&far).copied())
            .filter(|&b| g.state[b as usize] == BookState::Shelved)
            .collect();
        assert_eq!(filed, ours);
    }

    /// What the chooser shows a courier would carry is what it carries, to where it
    /// says: the room's books to a shelver that can file them or the room, and none of
    /// a veiled room's.
    #[test]
    fn a_couriers_reach_is_what_it_carries() {
        let mut g = Game::new(Layout::Great);
        let heap = g.nav.standable_near(Vec3::new(0.0, 0.0, 3.2));
        let n = g.lib.books.len() as u32;
        let cat = g.lib.catalog.departments[0].categories.start;
        let face = (0..g.lib.faces.len()).find(|&f| g.lib.faces[f].category == cat && g.lib.faces[f].case_idx == 2);
        let face = &g.lib.faces[face.unwrap()];
        let perch = g.nav.standable_near(face.center + face.normal * 1.2);
        g.spawn_familiar(Role::Shelver);
        g.post_familiar(0, perch);
        let to_shelver: Vec<u32> = (0..n).filter(|&b| g.lib.category_of_book(b) == cat).take(4).collect();
        let shelver = g.familiars[0].post.as_ref().unwrap();
        let to_room: Vec<u32> = (0..n)
            .filter(|&b| g.lib.dept_of_book(b) == 0 && !g.shelver_files(shelver, b))
            .take(3)
            .collect();
        let veiled: Vec<u32> = (0..n).filter(|&b| g.lib.dept_of_book(b) == 5).take(2).collect();
        let all = [to_shelver.clone(), to_room.clone(), veiled.clone()].concat();
        drop_round(&mut g, &all, heap);
        clear_round(&mut g, heap, &all);
        run(&mut g, 3.0);
        let reach = g.reach_at(Role::Courier, heap);
        let mut takes = reach.takes.clone();
        takes.sort();
        let mut want = [to_shelver.clone(), to_room.clone()].concat();
        want.sort();
        assert_eq!(takes, want);
        let to = |at: Vec3| reach.goals.iter().find(|g| g.0 == at).map(|g| (g.1, g.2.clone()));
        assert_eq!(to(perch), Some((4, "a shelver".to_string())));
        assert_eq!(to(g.lib.rooms[0].drop), Some((3, "Observatory".to_string())));
        g.spawn_familiar(Role::Courier);
        g.post_familiar(1, heap);
        run(&mut g, 180.0);
        assert!(
            want.iter()
                .all(|&b| g.loose.pose(b).0.distance(heap) > 4.0 || !g.loose.is_resting(b))
        );
        assert!(veiled.iter().all(|&b| g.loose.pose(b).0.distance(heap) < 4.0));
    }

    /// A chooser's trial post sees a gate lift (regression: its walks were kept from
    /// before, so a courier there was shown leaving books it would carry).
    #[test]
    fn a_reach_sees_a_gate_lift() {
        let mut g = Game::new(Layout::Great);
        let heap = g.nav.standable_near(Vec3::new(0.0, 0.0, 3.2));
        let veiled: Vec<u32> = (0..g.lib.books.len() as u32)
            .filter(|&b| g.lib.dept_of_book(b) == 5 && !g.lib.is_folio(b))
            .take(6)
            .collect();
        drop_round(&mut g, &veiled, heap);
        clear_round(&mut g, heap, &veiled);
        run(&mut g, 3.0);
        assert!(g.reach_at(Role::Courier, heap).takes.is_empty());
        g.open_all_gates();
        assert_eq!(g.reach_at(Role::Courier, heap).takes.len(), veiled.len());
    }

    /// G pressed at the floor and let go over a posted familiar takes that one back,
    /// as its tip says, and posts none (regression: it posted another at its perch).
    #[test]
    fn a_tap_let_go_over_a_perch_takes_it_back() {
        let mut g = Game::new(Layout::Hall);
        let mut audio = Audio::silent();
        g.spawn_familiar(Role::Shelver);
        g.spawn_familiar(Role::Shelver);
        let at = g.nav.standable_near(Vec3::new(0.0, 0.0, 3.5));
        clear_round(&mut g, at, &[]);
        g.post_familiar(0, at);
        g.player.pos = Vec3::new(0.0, 0.0, 6.5);
        run(&mut g, 3.0);
        // Pressed at the floor off to one side, then turned onto the perched bird.
        (g.player.yaw, g.player.pitch) = (0.6, -0.5);
        let press = Input {
            post_down: true,
            post_pressed: true,
            ..Input::default()
        };
        g.update(1.0 / 60.0, &press, &mut audio, true);
        assert!(g.posting.is_some());
        g.player.yaw = 0.0;
        g.player.pitch = libm::atanf((g.familiars[0].pos.y - g.player.eye().y) / at.distance(g.player.pos));
        let held = Input {
            post_down: true,
            ..Input::default()
        };
        g.update(1.0 / 60.0, &held, &mut audio, true);
        assert_eq!(g.aim, Aim::Familiar(0));
        g.update(1.0 / 60.0, &Input::default(), &mut audio, true);
        let posted: Vec<bool> = g.familiars().map(|(_, posted)| posted).collect();
        assert_eq!(posted, vec![false, false]);
    }

    /// The Grimoire's familiar entries give the numbers at the Wings in use.
    #[test]
    fn the_grimoire_gives_the_numbers() {
        let mut g = Game::new(Layout::Great);
        let shelver = g.familiar_detail(Upg::Shelver).unwrap();
        assert!(shelver.contains("within 4 m") && shelver.contains("10 m walk") && shelver.contains("4 at a time"));
        g.upg[upg_index(Upg::Wings)] = 2;
        let courier = g.familiar_detail(Upg::Courier).unwrap();
        assert!(courier.contains("within 6 m") && courier.contains("10 at a time") && courier.contains("Wings II"));
        assert_eq!(g.familiar_detail(Upg::Wings).unwrap().lines().count(), 3);
        println!("{shelver}\n{courier}\n{}", g.familiar_detail(Upg::Wings).unwrap());
    }

    /// A familiar with nothing to do round its post comes back to the shoulder after
    /// two minutes, and can be posted again.
    #[test]
    fn an_idle_familiar_comes_back() {
        let mut g = Game::new(Layout::Hall);
        g.spawn_familiar(Role::Courier);
        // The reading room's middle is kept clear of piles.
        let at = g.nav.standable_near(Vec3::new(0.0, 0.0, 3.5));
        clear_round(&mut g, at, &[]);
        g.post_familiar(0, at);
        run(&mut g, IDLE_HOME - 5.0);
        assert!(g.familiars[0].post.is_some(), "still posted before two minutes");
        run(&mut g, 10.0);
        assert!(g.familiars[0].post.is_none(), "back on the shoulder");
        g.post_familiar(0, at);
        assert_eq!(g.familiars[0].idle, 0.0);
    }
}
