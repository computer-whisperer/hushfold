//! Touching things in the library (`library::touch`): what a click, a thrown book or
//! a walk past one does, and the views a seat or an eyepiece gives. Touches are
//! this session's only; saves never see them.

use super::{Game, Input};
use crate::library::touch::{Does, Touchable, Touches};
#[cfg(test)]
use crate::library::touch::{Kick, Reacts};
use glam::{Vec2, Vec3};

/// Seconds a thrown book's strike waits before another may touch the same thing.
const STRIKE_GAP: f64 = 0.25;
/// How far out a brushed thing is re-armed, as a share of its reach.
const BRUSH_REARM: f32 = 1.3;
/// Seconds the eye takes to settle into a view and to come back from it.
const VIEW_EASE: f32 = 0.7;

/// How each touchable has been touched this session, by index.
#[derive(Default)]
pub(super) struct Touched {
    pub of: Vec<Touches>,
    /// Whether the player is within a brushed one's reach (it touches on coming in).
    near: Vec<bool>,
    /// When a thrown book last struck each, and the books in flight inside each (a
    /// book strikes as it comes in, once however long it is passing through).
    struck: Vec<f64>,
    inside: Vec<Vec<u32>>,
    /// Whether where the player stands has been read once: brushed things they
    /// start a session beside are not touched by their arriving.
    begun: bool,
}

impl Touched {
    pub fn new(n: usize) -> Touched {
        Touched {
            of: vec![Touches::default(); n],
            near: vec![false; n],
            struck: vec![f64::NEG_INFINITY; n],
            inside: vec![Vec::new(); n],
            begun: false,
        }
    }
}

/// Where the eye has gone: to a seat or an eyepiece, `from` where it stood, looking
/// along `look`, magnified `zoom` times; `k` how far it has got there (0 to 1), and
/// whether it is on its way back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub eye: Vec3,
    pub look: Vec3,
    pub zoom: f32,
    pub seat: bool,
    pub from_yaw: f32,
    pub from_pitch: f32,
    pub k: f32,
    pub leaving: bool,
    /// Looking along the view's line once got there (then free to look about).
    pub arrived: bool,
}

impl View {
    /// How far into the view the eye is, eased.
    pub fn eased(&self) -> f32 {
        let k = self.k.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// The look's yaw and pitch, as the player's.
    fn aim(&self) -> (f32, f32) {
        let l = self.look.normalize_or(Vec3::NEG_Z);
        (libm::atan2f(l.x, -l.z), libm::asinf(l.y.clamp(-1.0, 1.0)))
    }
}

impl Game {
    /// Touch touchable `i`, as a click does.
    pub(super) fn touch(&mut self, i: u32) {
        self.touched.of[i as usize].touch(self.clock);
        match self.lib.touchables[i as usize].does {
            Does::Nothing => {}
            Does::Sit { eye, facing } => self.enter_view(eye, Vec3::new(facing.x, 0.0, facing.z), 1.0, true),
            Does::Peer { eye, look, zoom } => self.enter_view(eye, look, zoom, false),
            Does::Recall => {
                let n = self.recall_all();
                if n == 0 {
                    self.hint = Some(("No familiar is out at its post.".into(), 2.0));
                } else {
                    let msg = if n == 1 {
                        "Your familiar comes home to you.".to_string()
                    } else {
                        format!("Your {n} familiars come home to you.")
                    };
                    self.hint = Some((msg, 2.5));
                }
            }
            Does::Plan => self.plan_open = true,
        }
    }

    fn enter_view(&mut self, eye: Vec3, look: Vec3, zoom: f32, seat: bool) {
        self.scoop = None;
        self.player.vel = Vec3::ZERO;
        self.player.view = Some(View {
            eye,
            look,
            zoom,
            seat,
            from_yaw: self.player.yaw,
            from_pitch: self.player.pitch,
            k: 0.0,
            leaving: false,
            arrived: false,
        });
    }

    /// Touchable `i` where it is now (going with what it rides), if it is there.
    pub(super) fn touchable(&self, i: usize) -> Option<Touchable> {
        let t = &self.lib.touchables[i];
        match t.rides {
            Some(m) => self.poses.get(m as usize).and_then(|p| t.posed(p)),
            None => Some(*t),
        }
    }

    /// The nearest touchable the ray from `o` along `d` meets within its reach and
    /// short of `max_t`: its index and how far along.
    pub(super) fn aimed_touchable(&self, o: Vec3, d: Vec3, max_t: f32) -> Option<(u32, f32)> {
        let mut best = None;
        let mut best_t = max_t;
        for i in 0..self.lib.touchables.len() {
            let Some(t) = self.touchable(i) else { continue };
            // Out of reach, or round the eye (a box the eye is in is never aimed at).
            if t.at.distance(o) > t.reach + t.half.length() || t.holds(o, 0.0) {
                continue;
            }
            if let Some(hit) = t.ray(o, d)
                && hit < best_t
                && hit <= t.reach
            {
                best = Some((i as u32, hit));
                best_t = hit;
            }
        }
        best
    }

    /// Thrown books striking what they strike, and the player brushing past what
    /// they brush; and the eye going into or out of a view (`playing`: the input is
    /// the player's, not a menu's).
    pub(super) fn update_touches(&mut self, dt: f32, input: &Input, playing: bool) {
        let clock = self.clock;
        let begun = std::mem::replace(&mut self.touched.begun, true);
        let flying: Vec<(u32, Vec3)> = self.loose.airborne().collect();
        let feet = self.player.pos;
        for i in 0..self.lib.touchables.len() {
            let r = &self.lib.touchables[i];
            if !r.struck && r.brush.is_none() {
                continue;
            }
            let Some(t) = self.touchable(i) else { continue };
            if t.struck {
                let inside = &mut self.touched.inside[i];
                let was = std::mem::take(inside);
                inside.extend(flying.iter().filter(|&&(_, p)| t.holds(p, 0.08)).map(|&(b, _)| b));
                let came_in = inside.iter().any(|b| !was.contains(b));
                if came_in && clock - self.touched.struck[i] >= STRIKE_GAP {
                    self.touched.struck[i] = clock;
                    self.touched.of[i].touch(clock);
                }
            }
            if let Some(r) = t.brush {
                let level = (t.at.y - feet.y) > -0.5 && (t.at.y - feet.y) < 3.0;
                let d = Vec2::new(t.at.x - feet.x, t.at.z - feet.z).length();
                let near = &mut self.touched.near[i];
                if !*near && level && d < r {
                    *near = true;
                    if begun {
                        self.touched.of[i].touch(clock);
                    }
                } else if *near && (!level || d > r * BRUSH_REARM) {
                    *near = false;
                }
            }
        }
        let Some(v) = &mut self.player.view else { return };
        let stir = input.forward != 0.0
            || input.strafe != 0.0
            || input.jump
            || input.primary_pressed
            || input.toss_pressed
            || input.armful_pressed;
        // A step (or a press) gets up at once, even on the way down.
        if !v.leaving && stir && playing {
            v.leaving = true;
        }
        v.k = (v.k + dt / VIEW_EASE * if v.leaving { -1.0 } else { 1.0 }).clamp(0.0, 1.0);
        if v.leaving && v.k <= 0.0 {
            self.player.view = None;
        }
    }

    /// Where the eye looks in a view, after the look of this frame: turned toward the
    /// view as the eye goes, and at an eyepiece kept near its line.
    pub(super) fn settle_view(&mut self) {
        let Some(v) = &mut self.player.view else { return };
        let (yaw, pitch) = v.aim();
        if v.leaving {
            return;
        }
        if !v.arrived {
            // Turned toward the view as the eye goes; looking about only once there.
            v.arrived = v.k >= 1.0;
            let (v, e) = (*v, v.eased());
            let turn =
                (yaw - v.from_yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            self.player.yaw = v.from_yaw + turn * e;
            self.player.pitch = v.from_pitch + (pitch - v.from_pitch) * e;
        } else if !v.seat {
            // An eyepiece lets the eye wander only a little.
            let off =
                (self.player.yaw - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            self.player.yaw = yaw + off.clamp(-0.08, 0.08);
            self.player.pitch = self.player.pitch.clamp(pitch - 0.06, pitch + 0.06);
        }
    }

    /// How touchable `i` has been touched this session.
    pub fn touches(&self, i: u32) -> &Touches {
        &self.touched.of[i as usize]
    }

    /// Script aid: the nearest touchable there now (not one waiting to come) whose
    /// name holds `word` (any case).
    pub fn touchable_named(&self, word: &str) -> Option<u32> {
        let word = word.to_lowercase();
        let eye = self.player.eye();
        (0..self.lib.touchables.len())
            .filter(|&i| self.lib.touchables[i].name.to_lowercase().contains(&word))
            .filter_map(|i| self.touchable(i).map(|t| (i as u32, t.at.distance(eye))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Script aid: touch the nearest touchable whose name holds `word`, as a click.
    pub fn script_touch(&mut self, word: &str) {
        match self.touchable_named(word) {
            Some(i) => self.touch(i),
            None => eprintln!("touch: nothing called {word:?}"),
        }
    }

    /// Script aid: face the nearest touchable whose name holds `word`.
    pub fn script_face_touchable(&mut self, word: &str) {
        let Some(i) = self.touchable_named(word) else {
            eprintln!("facetouch: nothing called {word:?}");
            return;
        };
        let at = self
            .touchable(i as usize)
            .map_or(self.lib.touchables[i as usize].at, |t| t.at);
        let d = (at - self.player.eye()).normalize_or(Vec3::NEG_Z);
        self.player.yaw = libm::atan2f(d.x, -d.z);
        self.player.pitch = libm::asinf(d.y.clamp(-1.0, 1.0));
    }

    /// Script aid: the touchables within 20 m, nearest first.
    pub fn script_list_touchables(&self) {
        let eye = self.player.eye();
        let mut near: Vec<(f32, usize)> = (self.lib.touchables.iter().enumerate())
            .map(|(i, t)| (t.at.distance(eye), i))
            .filter(|&(d, _)| d < 20.0)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (d, i) in near {
            let t = &self.lib.touchables[i];
            let at = t.at;
            eprintln!(
                "thing {i}: {} ({}) at {:.2} {:.2} {:.2}, {d:.1} m, touched {}",
                t.name,
                t.verb,
                at.x,
                at.y,
                at.z,
                self.touched.of[i].count()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Audio;
    use crate::game::familiar::Role;
    use crate::game::{Aim, BookState, EYE};
    use crate::library::Layout;
    use glam::Quat;

    fn run(g: &mut Game, secs: f32, input: &Input) {
        let mut audio = Audio::silent();
        for _ in 0..(secs * 60.0) as usize {
            g.update(1.0 / 60.0, input, &mut audio, true);
        }
    }

    /// Feet at `feet`, the eye looking at `at`.
    fn look(g: &mut Game, feet: Vec3, at: Vec3) {
        g.player.pos = feet;
        g.player.vel = Vec3::ZERO;
        let d = (at - (feet + Vec3::Y * EYE)).normalize();
        g.player.yaw = libm::atan2f(d.x, -d.z);
        g.player.pitch = libm::asinf(d.y);
    }

    fn click() -> Input {
        Input {
            primary_pressed: true,
            primary_down: true,
            ..Default::default()
        }
    }

    /// A ladder takes the aim in front of the case it leans on, and a click rolls it
    /// to the other end of its run, its box with it; but a run behind it that you
    /// carry a book of keeps the aim, so it never stops a book being filed.
    #[test]
    fn a_pushed_ladder_rolls_along_its_rail() {
        let mut g = Game::new(Layout::Hall);
        // A ladder in the wing open from the start.
        let face_of = |g: &Game, foot: Vec3| {
            (g.lib.faces.iter())
                .find(|f| (foot - f.center).dot(f.normal).abs() < 0.01 && (foot - f.center).dot(f.right).abs() < 1.4)
                .map(|f| (f.normal, f.category))
        };
        let (i, m, foot, n) = (0..g.lib.touchables.len() as u32)
            .filter(|&i| g.lib.touchables[i as usize].name.contains("ladder"))
            .find_map(|i| {
                let m = g.lib.touchables[i as usize].rides?;
                let foot = g.lib.movers[m as usize].pivot;
                let (n, cat) = face_of(&g, foot).expect("a ladder leans on a case");
                g.dept_open(g.lib.dept_of(cat)).then_some((i, m, foot, n))
            })
            .expect("a ladder in the West Wing");
        let middle = foot + Vec3::Y * 1.43 + n * 0.27;
        look(&mut g, foot + n * 1.9, middle);
        run(&mut g, 0.1, &Input::default());
        assert_eq!(g.aim, Aim::Touch(i));
        // The run behind it, as the aim finds it with the ladder out of reach.
        g.lib.touchables[i as usize].reach = 0.0;
        run(&mut g, 0.02, &Input::default());
        let Aim::Shelf { run: Some(behind), .. } = g.aim else {
            panic!("no run behind the ladder: {:?}", g.aim);
        };
        g.lib.touchables[i as usize].reach = crate::library::touch::REACH;
        let book = g.lib.series_books[behind.series as usize][0];
        g.held.push(book);
        run(&mut g, 0.02, &Input::default());
        assert!(matches!(g.aim, Aim::Shelf { run: Some(r), .. } if r.series == behind.series));
        g.held.clear();
        run(&mut g, 0.02, &click());
        assert_eq!(g.touches(i).count(), 1);
        run(&mut g, 3.0, &Input::default());
        let Some(Reacts {
            kick: Kick::Flips { by, .. },
            ..
        }) = g.lib.movers[m as usize].reacts
        else {
            panic!("a ladder flips along its run");
        };
        let rolled = g.poses[m as usize].point(foot);
        assert!(
            rolled.distance(foot + by) < 1e-3,
            "rolled to {rolled}, not {}",
            foot + by
        );
        let moved = g.touchable(i as usize).expect("there").at;
        assert!(moved.distance(g.lib.touchables[i as usize].at + by) < 1e-3);
        // Pushed again, it rolls back.
        g.touch(i);
        run(&mut g, 3.0, &Input::default());
        assert!(g.poses[m as usize].point(foot).distance(foot) < 1e-3);
    }

    /// Sitting, the eye goes to the seat and stays there, the body still, until a
    /// step stands it up again.
    #[test]
    fn a_chair_is_sat_in_until_you_walk_on() {
        let mut g = Game::new(Layout::Great);
        let i = g.touchable_named("chair").expect("the atrium has chairs");
        let Does::Sit { eye, .. } = g.lib.touchables[i as usize].does else {
            panic!("a chair is to sit in");
        };
        let feet = g.player.pos;
        g.touch(i);
        run(&mut g, 1.0, &Input::default());
        assert!(g.player.eye().distance(eye) < 1e-4, "{}", g.player.eye());
        assert!(g.player.viewing() && g.aim == Aim::None);
        // Pressing on things while seated stands you up and does nothing else.
        run(&mut g, 0.5, &click());
        assert!(!g.player.viewing());
        run(&mut g, 1.0, &Input::default());
        assert!(g.player.view.is_none());
        assert!(g.player.pos.distance(feet) < 1e-3, "the body stayed put");
        assert!(g.player.eye().distance(feet + Vec3::Y * EYE) < 0.05);
        // A step on the way down gets up again from where the eye had got to.
        let walk = Input {
            forward: 1.0,
            ..Default::default()
        };
        g.touch(i);
        run(&mut g, 0.3, &Input::default());
        let k = g.player.view.expect("sitting down").k;
        assert!(k > 0.3 && k < 0.6, "{k}");
        run(&mut g, 0.2, &walk);
        assert!(g.player.view.is_some_and(|v| v.leaving) && g.player.pos.distance(feet) < 1e-3);
        run(&mut g, 0.8, &walk);
        assert!(g.player.view.is_none() && g.player.pos.distance(feet) > 0.5);
    }

    /// However long you sit, a step gets you up at once; while seated, the other
    /// buttons do nothing but that (a toss doesn't throw).
    #[test]
    fn a_long_sit_ends_at_a_step_and_buttons_wait() {
        let mut g = Game::new(Layout::Great);
        let i = g.touchable_named("chair").expect("the atrium has chairs");
        let b = (0..g.lib.books.len() as u32)
            .find(|&b| g.state[b as usize] == BookState::Loose && g.loose.is_resting(b))
            .expect("a loose book");
        g.loose.take(&[b]);
        g.state[b as usize] = BookState::Held;
        g.held.push(b);
        g.touch(i);
        run(&mut g, 20.0, &Input::default());
        let toss = Input {
            toss_pressed: true,
            toss_down: true,
            ..Default::default()
        };
        run(&mut g, 1.0 / 60.0, &toss);
        run(&mut g, 0.5, &Input::default());
        assert_eq!(g.held, vec![b], "nothing thrown from the chair");
        run(&mut g, 0.5, &Input::default());
        assert!(g.player.view.is_none(), "the press got you up");
        g.touch(i);
        run(&mut g, 20.0, &Input::default());
        let walk = Input {
            forward: 1.0,
            ..Default::default()
        };
        run(&mut g, 0.8, &walk);
        assert!(g.player.view.is_none(), "up within the ease, however long you sat");
    }

    /// A loose book seen through a ladder's rungs is taken, not the ladder pushed; a
    /// box round the eye is never aimed at; a brushed thing you start beside isn't
    /// touched by your arriving.
    #[test]
    fn what_a_touchable_leaves_be() {
        let mut g = Game::new(Layout::Hall);
        let i = g.touchable_named("ladder").expect("ladders");
        let ladder = g.lib.touchables[i as usize];
        let m = ladder.rides.expect("it rides its ladder");
        let foot = g.lib.movers[m as usize].pivot;
        let n = (ladder.rot * Vec3::Z).with_y(0.0).normalize();
        let b = (0..g.lib.books.len() as u32)
            .find(|&b| g.state[b as usize] == BookState::Loose && g.loose.is_resting(b))
            .expect("a loose book");
        g.loose.take(&[b]);
        g.loose.throw(
            b,
            foot + n * 0.25 + Vec3::Y * 0.05,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::ZERO,
            0.0,
        );
        run(&mut g, 1.0, &Input::default());
        let lying = g.loose.pose(b).0;
        look(&mut g, foot + n * 1.6, lying);
        run(&mut g, 0.02, &Input::default());
        assert!(matches!(g.aim, Aim::Loose { book, .. } if book == b), "{:?}", g.aim);

        let eye = g.player.eye();
        let around = g.lib.touchable(Touchable::new("A cloud", "", eye, Vec3::splat(1.0)));
        let (feet, _) = g.lib.spawn;
        let mat = g
            .lib
            .touchable(Touchable::new("A mat", "", feet, Vec3::splat(0.3)).brushed(1.0));
        g.touched = Touched::new(g.lib.touchables.len());
        g.player.pos = feet;
        look(&mut g, feet, feet + Vec3::new(0.0, 1.0, -3.0));
        run(&mut g, 0.5, &Input::default());
        assert_eq!(g.touches(mat).count(), 0, "began beside it");
        g.player.pos = feet;
        let eye = g.player.eye();
        g.lib.touchables[around as usize].at = eye;
        run(&mut g, 0.02, &Input::default());
        assert_ne!(g.aim, Aim::Touch(around), "a box round the eye");
    }

    /// A thrown book through a struck thing touches it once as it passes; walking up
    /// to a brushed one touches it once each time you come.
    #[test]
    fn strikes_and_brushes_touch() {
        let mut g = Game::new(Layout::Hall);
        let (feet, yaw) = g.lib.spawn;
        let ahead = Vec3::new(libm::sinf(yaw), 0.0, -libm::cosf(yaw));
        let gong = g.lib.touchable(
            Touchable::new(
                "A gong",
                "strike it",
                feet + ahead * 2.5 + Vec3::Y * 1.5,
                Vec3::splat(0.6),
            )
            .struck(),
        );
        let mat = g
            .lib
            .touchable(Touchable::new("A mat", "", feet + ahead * 1.5, Vec3::splat(0.3)).brushed(0.8));
        g.touched = Touched::new(g.lib.touchables.len());
        let b = (0..g.lib.books.len() as u32)
            .find(|&b| g.state[b as usize] == BookState::Loose && g.loose.is_resting(b))
            .expect("a loose book");
        g.loose.take(&[b]);
        g.loose
            .throw(b, feet + Vec3::Y * 1.55, ahead * 9.0, Quat::IDENTITY, Vec3::ZERO, 0.0);
        run(&mut g, 1.0, &Input::default());
        assert_eq!(g.touches(gong).count(), 1);
        assert_eq!(g.touches(mat).count(), 0);
        // Along a long thing (a dragon's spine), a book passing through strikes it once.
        let spine = g.lib.touchable(
            Touchable::new(
                "A spine",
                "",
                feet + ahead * 4.0 + Vec3::Y * 1.5,
                Vec3::new(8.0, 3.0, 8.0),
            )
            .struck(),
        );
        g.touched = Touched::new(g.lib.touchables.len());
        g.loose.take(&[b]);
        g.loose
            .throw(b, feet + Vec3::Y * 1.55, ahead * 9.0, Quat::IDENTITY, Vec3::ZERO, 0.0);
        run(&mut g, 1.5, &Input::default());
        assert_eq!(g.touches(spine).count(), 1, "once on the way through");
        let stand = |g: &mut Game, from_mat: f32| {
            g.player.pos = feet + ahead * (1.5 - from_mat);
            run(g, 0.2, &Input::default());
        };
        stand(&mut g, 0.7);
        assert_eq!(g.touches(mat).count(), 1, "came up to it");
        stand(&mut g, 0.3);
        stand(&mut g, 0.9);
        assert_eq!(g.touches(mat).count(), 1, "once a visit");
        stand(&mut g, 1.2);
        stand(&mut g, 0.5);
        assert_eq!(g.touches(mat).count(), 2, "and again on coming back");
    }

    /// A recall bell calls every posted familiar home, leaving riding ones be.
    #[test]
    fn a_recall_bell_calls_the_familiars_home() {
        let mut g = Game::new(Layout::Hall);
        g.spawn_familiar(Role::Shelver);
        g.spawn_familiar(Role::Courier);
        g.spawn_familiar(Role::Courier);
        for (k, i) in [0, 2].into_iter().enumerate() {
            let post = g.nav.standable_near(Vec3::new(2.0 * k as f32, 0.0, 3.5));
            g.post_familiar(i, post);
        }
        let bell = g
            .lib
            .touchable(Touchable::new("A bell", "ring it", Vec3::Y, Vec3::ONE).does(Does::Recall));
        g.touched = Touched::new(g.lib.touchables.len());
        g.touch(bell);
        assert!(g.familiars().all(|(_, posted)| !posted));
        assert_eq!(g.familiars().count(), 3);
    }

    /// A plan board opens the plan (the main loop takes it up and shows it).
    #[test]
    fn a_plan_board_opens_the_plan() {
        let mut g = Game::new(Layout::Great);
        let board = g
            .lib
            .touchable(Touchable::new("A plan", "read it", Vec3::Y, Vec3::ONE).does(Does::Plan));
        g.touched = Touched::new(g.lib.touchables.len());
        assert!(!g.plan_open);
        g.touch(board);
        assert!(g.plan_open);
    }
}
