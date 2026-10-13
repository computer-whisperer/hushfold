//! Things in the library to touch: a ladder pushed along its rail, a globe spun, a
//! bell rung. Aiming at one names it and a click touches it; a thrown book striking
//! one, or walking past one, can touch it too. A touch plays what waits for it, as a
//! finish plays what waits for that (`celebrate`): movers that react (`Reacts`),
//! movers that heed the player near them (`Heeds`), and sparks and sounds
//! (`When::Touched`). Looks and sounds only, as motion is: nothing touchable is in
//! anyone's way, no book moves, and saves never see a touch. A few do something of
//! the game's own (`Does`): a chair to sit in, an eyepiece to look through, a bell
//! that calls the familiars home, a plan of the library.

use super::Library;
use super::motion::Pose;
use crate::world::ray_box;
use glam::{Quat, Vec3};
use std::f32::consts::PI;

/// How far off a touchable can be touched unless it says otherwise: from the eye to
/// where the aim meets it.
pub const REACH: f32 = 3.5;

/// Something to touch: found by a ray through its box (centre `at`, turned `rot`,
/// `half` its size each way), called `name`, touched to `verb` (the crosshair's tip:
/// "A library ladder · [take] push it"). The aim stops where sight is stopped, so a
/// box inside a solid that stops sight (a hearth's guard) is never found: put it where
/// the eye can reach it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touchable {
    pub name: &'static str,
    pub verb: &'static str,
    /// What touching it does in words after an odd number of touches, for one that
    /// turns over (a candle put out, then lit again).
    pub again: Option<&'static str>,
    pub at: Vec3,
    pub rot: Quat,
    pub half: Vec3,
    /// How far off it can be touched.
    pub reach: f32,
    /// A thrown book passing through its box touches it (at most every quarter second).
    pub struck: bool,
    /// Walking within this many metres of its middle (across the floor) touches it,
    /// once each time you come, if its middle is under 3 m over the feet (hung things
    /// are brushed through a second box beneath them, of no size and no reach).
    pub brush: Option<f32>,
    pub does: Does,
    /// A mover its box goes with (laid down where that is at rest): a ladder rolled
    /// along, a cat that comes once a room is finished (not there to touch till then).
    pub rides: Option<u32>,
    /// Open work, like a ladder's rungs: a loose book seen through it keeps the aim.
    pub see_through: bool,
}

/// What a touch does in the game, besides what waits for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    Nothing,
    /// A seat: the eye eases down to `eye`, looking along `facing` (level), until you
    /// walk on.
    Sit {
        eye: Vec3,
        facing: Vec3,
    },
    /// An eyepiece: the eye goes to `eye`, looking along `look`, magnified `zoom` times,
    /// until you walk on.
    Peer {
        eye: Vec3,
        look: Vec3,
        zoom: f32,
    },
    /// Every familiar at its post comes home to the shoulder.
    Recall,
    /// The plan of the library opens.
    Plan,
}

impl Touchable {
    /// A box `size` round `at`, square to the world (`turned` to turn it), touched by a
    /// click from within `REACH`.
    pub fn new(name: &'static str, verb: &'static str, at: Vec3, size: Vec3) -> Touchable {
        Touchable {
            name,
            verb,
            again: None,
            at,
            rot: Quat::IDENTITY,
            half: size * 0.5,
            reach: REACH,
            struck: false,
            brush: None,
            does: Does::Nothing,
            rides: None,
            see_through: false,
        }
    }

    /// Touched once (and every other time after), what touching it does is `again`.
    pub fn toggles(self, again: &'static str) -> Touchable {
        Touchable {
            again: Some(again),
            ..self
        }
    }

    /// What touching it does in words, touched `count` times so far.
    pub fn verb_after(&self, count: u32) -> &'static str {
        match self.again {
            Some(again) if count % 2 == 1 => again,
            _ => self.verb,
        }
    }

    pub fn turned(self, rot: Quat) -> Touchable {
        Touchable { rot, ..self }
    }

    pub fn reach(self, reach: f32) -> Touchable {
        Touchable { reach, ..self }
    }

    /// Thrown books striking it touch it.
    pub fn struck(self) -> Touchable {
        Touchable { struck: true, ..self }
    }

    /// Walking within `r` m of it touches it.
    pub fn brushed(self, r: f32) -> Touchable {
        Touchable { brush: Some(r), ..self }
    }

    pub fn does(self, does: Does) -> Touchable {
        Touchable { does, ..self }
    }

    /// A loose book seen through it keeps the aim (it is open work, like a ladder).
    pub fn see_through(self) -> Touchable {
        Touchable {
            see_through: true,
            ..self
        }
    }

    /// Its box goes with mover `m`.
    pub fn riding(self, m: u32) -> Touchable {
        Touchable { rides: Some(m), ..self }
    }

    /// Where its box is with what it rides posed as `pose`, if it is there.
    pub fn posed(&self, pose: &Pose) -> Option<Touchable> {
        pose.shown().then(|| Touchable {
            at: pose.point(self.at),
            rot: pose.turn * self.rot,
            half: self.half * pose.scale,
            ..*self
        })
    }

    /// How far along the ray from `o` (along unit `d`) it meets the box, if it does.
    pub fn ray(&self, o: Vec3, d: Vec3) -> Option<f32> {
        let inv = self.rot.inverse();
        ray_box(inv * (o - self.at), inv * d, -self.half, self.half)
    }

    /// Whether `p` is inside its box grown `margin` each way.
    pub fn holds(&self, p: Vec3, margin: f32) -> bool {
        let q = self.rot.inverse() * (p - self.at);
        q.abs().cmple(self.half + Vec3::splat(margin)).all()
    }
}

/// How a touchable has been touched this session: when, each time (on the game's
/// clock, in order). All are kept, few as a session's are: what a touch starts may
/// still be playing out after many more (a ladder pushed to and fro, a globe spun
/// again and again, a delayed answer), and only all of them say where it has got to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Touches {
    times: Vec<f64>,
}

impl Touches {
    pub fn touch(&mut self, t: f64) {
        debug_assert!(self.times.last().is_none_or(|&l| l <= t), "touched back in time");
        self.times.push(t);
    }

    pub fn count(&self) -> u32 {
        self.times.len() as u32
    }

    pub fn latest(&self) -> Option<f64> {
        self.times.last().copied()
    }

    /// When each touch made by `t` was, earliest first.
    pub fn by(&self, t: f64) -> &[f64] {
        &self.times[..self.times.partition_point(|&k| k <= t)]
    }
}

/// How a mover answers touches of touchable `to`, `delay` seconds after each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reacts {
    pub to: u32,
    pub kick: Kick,
    pub delay: f32,
}

impl Reacts {
    pub fn new(to: u32, kick: Kick) -> Reacts {
        Reacts { to, kick, delay: 0.0 }
    }

    pub fn after(self, delay: f32) -> Reacts {
        Reacts { delay, ..self }
    }
}

/// What a touch does to a mover, on top of its own motion and about its pivot.
/// Turns are right-handed about their axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kick {
    /// Spun: turns `angle` radians about `axis` over `secs`, fast at first and slowing
    /// evenly to a stop, as friction stops it. Touches add up: a globe spun again
    /// while turning turns on further.
    Spin { axis: Vec3, angle: f32, secs: f32 },
    /// Struck: swings `amp` radians either way about `axis`, once every `period`,
    /// dying away over `secs`: a bell, a chime, a lamp knocked.
    Ring {
        axis: Vec3,
        amp: f32,
        period: f32,
        secs: f32,
    },
    /// There and back: moves `by` and turns by `turn` over `secs`, stays `hold`
    /// seconds, and comes back as it went: a page turned over and back, a head bobbed.
    Goes { by: Vec3, turn: Quat, secs: f32, hold: f32 },
    /// Each touch turns it over to the other of two states, over `secs`: at rest, or
    /// moved `by`, turned by `turn`, grown to `scale` of its size (0: gone) and glowing
    /// `glow` times as bright (with the lights it carries; 0: out): a ladder pushed
    /// along its rail, a lamp put out, a candle snuffed. The turn goes the short way
    /// round, so more than half a turn takes two movers, one riding the other.
    Flips {
        by: Vec3,
        turn: Quat,
        scale: f32,
        glow: f32,
        secs: f32,
    },
    /// Flares: its glow (and its lights) at once `glow` times as bright, settling back
    /// over `secs`: a fire stirred.
    Flares { glow: f32, secs: f32 },
}

/// What touches have done to a mover by some time, about its pivot: turned, grown to
/// `scale` of its size, then moved `by`, and glowing `glow` times as bright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kicked {
    pub turn: Quat,
    pub scale: f32,
    pub by: Vec3,
    pub glow: f32,
}

impl Kicked {
    fn turned(turn: Quat) -> Kicked {
        Kicked {
            turn,
            scale: 1.0,
            by: Vec3::ZERO,
            glow: 1.0,
        }
    }
}

impl Kick {
    /// What the touches `h` have done to it by time `t`.
    pub fn at(&self, h: &Touches, t: f64) -> Kicked {
        let times = h.by(t);
        // The touches since `t - secs` (those before have played out), and their ages.
        let since = |secs: f32| &times[times.partition_point(|&k| k < t - secs as f64)..];
        let ages = |secs: f32| since(secs).iter().map(move |&k| (t - k) as f32);
        match *self {
            Kick::Spin { axis, angle, secs } => {
                // Slowing evenly: the turn so far is 1 - (1 - x)² of it.
                let secs = secs.max(1e-3);
                let part = |a: f32| {
                    let x = (a / secs).min(1.0);
                    1.0 - (1.0 - x) * (1.0 - x)
                };
                let whole = (times.len() - since(secs).len()) as f64 * angle as f64;
                let turned = whole + ages(secs).map(|a| (angle * part(a)) as f64).sum::<f64>();
                let a = turned.rem_euclid(std::f64::consts::TAU) as f32;
                Kicked::turned(Quat::from_axis_angle(axis.normalize(), a))
            }
            Kick::Ring {
                axis,
                amp,
                period,
                secs,
            } => {
                let (secs, period) = (secs.max(1e-3), period.max(1e-3));
                let swing: f32 = ages(secs * 2.0)
                    .map(|a| libm::expf(-3.0 * a / secs) * libm::sinf(a / period * 2.0 * PI))
                    .sum();
                let a = (amp * swing).clamp(-amp * 1.5, amp * 1.5);
                Kicked::turned(Quat::from_axis_angle(axis.normalize(), a))
            }
            Kick::Goes { by, turn, secs, hold } => {
                let secs = secs.max(1e-3);
                let there = |a: f32| {
                    let x = if a < secs {
                        a / secs
                    } else if a < secs + hold {
                        1.0
                    } else {
                        1.0 - (a - secs - hold) / secs
                    };
                    smooth(x)
                };
                let k = ages(secs * 2.0 + hold).map(there).fold(0.0, f32::max);
                Kicked {
                    by: by * k,
                    ..Kicked::turned(Quat::IDENTITY.slerp(turn, k))
                }
            }
            Kick::Flips {
                by,
                turn,
                scale,
                glow,
                secs,
            } => {
                // From where it had got to at each touch toward the state that touch
                // turned it to, from the last touch it had come to rest before.
                let ease = |from: f32, to: f32, a: f32| from + (to - from) * smooth(a / secs.max(1e-3));
                let rested = (1..times.len())
                    .rev()
                    .find(|&i| times[i] - times[i - 1] >= secs as f64)
                    .unwrap_or(0);
                let mut to = (rested % 2) as f32;
                let (mut from, mut since) = (to, None::<f64>);
                for &k in &times[rested..] {
                    let now = since.map_or(to, |s| ease(from, to, (k - s) as f32));
                    (from, to, since) = (now, 1.0 - to, Some(k));
                }
                let s = since.map_or(to, |s| ease(from, to, (t - s) as f32));
                Kicked {
                    turn: Quat::IDENTITY.slerp(turn, s),
                    scale: 1.0 + (scale - 1.0) * s,
                    by: by * s,
                    glow: 1.0 + (glow - 1.0) * s,
                }
            }
            Kick::Flares { glow, secs } => {
                const RISE: f32 = 0.12;
                let secs = secs.max(1e-3);
                let lit: f32 = ages(RISE + secs * 4.0)
                    .map(|a| {
                        if a < RISE {
                            a / RISE
                        } else {
                            libm::expf(-3.0 * (a - RISE) / secs)
                        }
                    })
                    .sum();
                Kicked {
                    glow: 1.0 + (glow - 1.0) * lit.min(1.0),
                    ..Kicked::turned(Quat::IDENTITY)
                }
            }
        }
    }
}

/// How a mover heeds the eye near it, from where its pivot rests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heeds {
    /// Turns about `axis` (up to `max` radians either way from `ahead`, the way it
    /// looks at rest) to look toward the eye within `range` m, easing in from there;
    /// and back to `ahead` as the eye goes round behind it: an owl's head.
    Watches {
        axis: Vec3,
        ahead: Vec3,
        max: f32,
        range: f32,
    },
    /// Glows up to `glow` times as bright (with its lights) as the eye comes within
    /// `range` m, all of it from a third of the way in: harp strings shimmering.
    Glows { glow: f32, range: f32 },
}

impl Heeds {
    /// Its turn about its pivot and the factor on its glow, with the eye at `eye`.
    pub fn at(&self, pivot: Vec3, eye: Vec3) -> (Quat, f32) {
        let d = eye - pivot;
        match *self {
            Heeds::Watches {
                axis,
                ahead,
                max,
                range,
            } => {
                let axis = axis.normalize();
                let flat = |v: Vec3| v - axis * v.dot(axis);
                let (a, e) = (flat(ahead), flat(d));
                if e.length_squared() < 1e-6 || a.length_squared() < 1e-6 {
                    return (Quat::IDENTITY, 1.0);
                }
                let angle = libm::atan2f(a.cross(e).dot(axis), a.dot(e));
                let near = smooth((range - d.length()) / (range * 0.3).max(1e-3));
                let behind = 1.0 - smooth((angle.abs() - max) / (PI - max).max(1e-3));
                let turn = angle.clamp(-max, max) * near * behind;
                (Quat::from_axis_angle(axis, turn), 1.0)
            }
            Heeds::Glows { glow, range } => {
                let near = smooth((range - d.length()) / (range * 2.0 / 3.0).max(1e-3));
                (Quat::IDENTITY, 1.0 + (glow - 1.0) * near)
            }
        }
    }
}

/// Smoothstep of `x` clamped to 0..1.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Library {
    /// Something to touch; its index is what movers, sparks and sounds wait on.
    pub fn touchable(&mut self, t: Touchable) -> u32 {
        if let Some(m) = t.rides {
            assert!(
                (m as usize) < self.movers.len(),
                "a touchable rides a mover made before it"
            );
        }
        self.touchables.push(t);
        self.touchables.len() as u32 - 1
    }

    /// Mover `m` answers touches as `r` says.
    pub fn reacting(&mut self, m: u32, r: Reacts) {
        assert!(
            (r.to as usize) < self.touchables.len(),
            "a mover reacts to a touchable made before it"
        );
        self.movers[m as usize].reacts = Some(r);
    }

    /// Mover `m` heeds the eye near it as `h` says.
    pub fn heeding(&mut self, m: u32, h: Heeds) {
        self.movers[m as usize].heeds = Some(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touched(times: &[f64]) -> Touches {
        let mut h = Touches::default();
        for &t in times {
            h.touch(t);
        }
        h
    }

    /// A spun thing turns all of its angle and stops; spun again while turning, it
    /// turns on by another, however many times.
    #[test]
    fn spins_add_up_and_stop() {
        let spin = Kick::Spin {
            axis: Vec3::Y,
            angle: 1.0,
            secs: 4.0,
        };
        let angle = |h: &Touches, t: f64| spin.at(h, t).turn.angle_between(Quat::IDENTITY);
        let once = touched(&[10.0]);
        assert_eq!(angle(&once, 9.0), 0.0, "not before it was touched");
        assert!(angle(&once, 11.0) > 0.4 && angle(&once, 11.0) < 1.0);
        assert!((angle(&once, 14.0) - 1.0).abs() < 1e-4);
        assert!((angle(&once, 100.0) - 1.0).abs() < 1e-4);
        let twice = touched(&[10.0, 11.0]);
        assert!((angle(&twice, 20.0) - 2.0).abs() < 1e-4);
        let many = touched(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let turned = spin.at(&many, 50.0).turn;
        assert!(turned.abs_diff_eq(Quat::from_rotation_y(6.0), 1e-4), "{turned}");
    }

    /// Each touch flips it over, from wherever it had got to; one not yet made
    /// doesn't count.
    #[test]
    fn flips_turn_over_from_where_they_are() {
        let flip = Kick::Flips {
            by: Vec3::X,
            turn: Quat::IDENTITY,
            scale: 1.0,
            glow: 0.2,
            secs: 2.0,
        };
        let x = |h: &Touches, t: f64| flip.at(h, t).by.x;
        let once = touched(&[5.0]);
        assert_eq!(x(&once, 4.0), 0.0);
        assert!((x(&once, 6.0) - 0.5).abs() < 1e-4, "halfway at half the time");
        assert_eq!(x(&once, 8.0), 1.0);
        assert!((flip.at(&once, 8.0).glow - 0.2).abs() < 1e-6, "dimmed with it");
        // Turned back halfway over: from a half, back to none, never jumping.
        let back = touched(&[5.0, 6.0]);
        assert!((x(&back, 6.0) - 0.5).abs() < 1e-4);
        assert!(x(&back, 6.5) < 0.5 && x(&back, 6.5) > 0.0);
        assert_eq!(x(&back, 9.0), 0.0);
        let five = touched(&[1.0, 10.0, 20.0, 30.0, 40.0]);
        assert_eq!(x(&five, 50.0), 1.0, "five touches leave it over");
        assert_eq!(x(&five, 39.0), 0.0, "four, by then");
    }

    /// A ring dies away; a flare settles; a there-and-back comes back.
    #[test]
    fn rings_flares_and_goes_settle() {
        let h = touched(&[0.0]);
        let ring = Kick::Ring {
            axis: Vec3::X,
            amp: 0.3,
            period: 0.8,
            secs: 3.0,
        };
        let swing = |t: f64| ring.at(&h, t).turn.angle_between(Quat::IDENTITY);
        assert!(swing(0.2) > 0.1);
        assert!(swing(9.0) < 1e-6);
        let flare = Kick::Flares { glow: 3.0, secs: 2.0 };
        assert!(flare.at(&h, 0.12).glow > 2.9);
        assert!(flare.at(&h, 10.0).glow < 1.01);
        let none = Kick::Goes {
            by: Vec3::Y,
            turn: Quat::IDENTITY,
            secs: 0.0,
            hold: 0.0,
        };
        assert!(none.at(&h, 0.0).by.is_finite(), "no time to go in is no NaN");
        let goes = Kick::Goes {
            by: Vec3::Y,
            turn: Quat::IDENTITY,
            secs: 1.0,
            hold: 2.0,
        };
        assert_eq!(goes.at(&h, 2.0).by, Vec3::Y);
        assert_eq!(goes.at(&h, 5.0).by, Vec3::ZERO);
    }

    /// Pushed to and fro faster than it rolls, many times over, it never jumps: from
    /// one frame to the next it moves no more than it rolls at its fastest.
    #[test]
    fn many_quick_touches_never_jump() {
        let flip = Kick::Flips {
            by: Vec3::X,
            turn: Quat::IDENTITY,
            scale: 1.0,
            glow: 1.0,
            secs: 2.2,
        };
        let spin = Kick::Spin {
            axis: Vec3::Y,
            angle: 6.0,
            secs: 4.0,
        };
        let pushes: Vec<f64> = (0..12).map(|k| k as f64 * 0.3).collect();
        let h = touched(&pushes);
        let fastest = 1.5 / 2.2 / 60.0 + 1e-4;
        let turn = |t: f64| spin.at(&h, t).turn;
        // Each spin slows evenly from 2 angle / secs: as fast as those still going.
        let speed = |t: f64| -> f32 {
            (pushes.iter())
                .map(|&k| (t - k) as f32 / 4.0)
                .filter(|x| (0.0..1.0).contains(x))
                .map(|x| 2.0 * 6.0 / 4.0 * (1.0 - x))
                .sum()
        };
        for f in 0..300 {
            let (a, b) = (f as f64 / 60.0, (f + 1) as f64 / 60.0);
            let step = (flip.at(&h, b).by.x - flip.at(&h, a).by.x).abs();
            assert!(step <= fastest, "frame {f}: {step}");
            let turned = turn(a).angle_between(turn(b));
            assert!(turned <= speed(a) / 60.0 + 1e-3, "frame {f}: turned {turned}");
        }
    }

    /// Answering after a delay, it answers every touch, each in its time.
    #[test]
    fn a_delayed_answer_waits_for_each_touch() {
        let flip = Kick::Flips {
            by: Vec3::X,
            turn: Quat::IDENTITY,
            scale: 1.0,
            glow: 1.0,
            secs: 0.5,
        };
        let h = touched(&[0.0, 0.1, 0.2, 0.3, 0.4]);
        let x = |t: f64| flip.at(&h, t - 1.0).by.x;
        assert_eq!(x(0.45), 0.0, "nothing before the delay");
        assert!(x(1.05) > 0.0 && x(1.05) < 0.1);
        assert_eq!(x(3.0), 1.0, "five touches leave it over");
    }

    /// An owl looks toward the eye in front of it, as far as it can turn, and back
    /// ahead as the eye goes round behind it or off out of range.
    #[test]
    fn a_watcher_turns_to_look() {
        let owl = Heeds::Watches {
            axis: Vec3::Y,
            ahead: Vec3::Z,
            max: 1.2,
            range: 6.0,
        };
        let turn = |eye: Vec3| {
            let (q, _) = owl.at(Vec3::ZERO, eye);
            libm::atan2f((q * Vec3::Z).x, (q * Vec3::Z).z)
        };
        assert!(turn(Vec3::new(0.0, 0.0, 3.0)).abs() < 1e-4);
        assert!((turn(Vec3::new(2.0, 0.0, 2.0)) - PI / 4.0).abs() < 1e-3);
        assert!(
            (turn(Vec3::new(3.0, 0.0, 0.5)) - 1.2).abs() < 0.05,
            "as far as it turns"
        );
        assert!(turn(Vec3::new(0.01, 0.0, -3.0)).abs() < 1e-3, "behind it");
        assert!(turn(Vec3::new(9.0, 0.0, 9.0)).abs() < 1e-4, "out of range");
    }

    /// A ray finds a turned box where it is, and misses beside it.
    #[test]
    fn rays_find_turned_boxes() {
        let t = Touchable::new("A box", "touch it", Vec3::new(0.0, 1.0, -3.0), Vec3::new(2.0, 0.2, 0.2))
            .turned(Quat::from_rotation_y(PI / 2.0));
        let hit = t.ray(Vec3::new(0.0, 1.0, 0.0), -Vec3::Z).expect("straight on");
        assert!((hit - 2.0).abs() < 1e-4, "{hit}");
        assert!(
            t.ray(Vec3::new(0.3, 1.0, 0.0), -Vec3::Z).is_none(),
            "turned, it is narrow across x"
        );
        assert!(t.holds(Vec3::new(0.0, 1.0, -3.9), 0.0));
        assert!(!t.holds(Vec3::new(0.3, 1.0, -3.0), 0.05));
    }
}
