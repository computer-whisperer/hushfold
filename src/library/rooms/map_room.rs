//! The Map Room: department 4, first floor, north side. An open chart floor down the
//! middle, a great globe over a compass rose set in the floor and a long map table
//! under a little ship sailing the air; the books stand in alcoves off both side walls
//! (racks of rolled maps on the backs of the first ones) and along the far and near
//! walls, with maps hung over them.
//!
//! Once the room is finished the world is charted: lines of latitude and longitude
//! rise out of the globe's seas and a warm light comes up over it, rhumb lines spread
//! glowing across the chart floor from the compass rose and settle into brass, and the
//! ship comes about, leaves the map table and sails round the globe from then on. A
//! little globe rises on the cornice by each category's sign as the category is
//! finished.
//!
//! The great globe can be spun, and the ship rocked on its swell by a touch or a
//! thrown book.

use super::*;
use crate::audio::Sfx;
use crate::gfx::Vertex;
use crate::library::touch::{Kick, Reacts, Touchable};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// Where the dividers between the side alcoves stand (the middle of each one's
/// footprint): the first a pair of wall cases backed by a map rack, the others double
/// cases. All reach from the side walls to |a| = `INNER`.
const DIVIDERS: [f32; 3] = [20.41, 24.1, 27.8];
/// The back of the first divider's cases (its rack stands before it).
const RACK_BACK: f32 = 20.38;
const RACK_FRONT: f32 = 19.93;
/// Where the cases of a divider stand across the room, as |a|.
const UNITS: [f32; 2] = [10.95, 8.25];
/// Where the dividers end toward the middle of the room, as |a|.
const INNER: f32 = 6.91;
/// The alcoves' back cases, on the side walls.
const BACKS: [f32; 3] = [22.25, 25.95, 29.79];
/// The globe and its compass rose, and the map table.
const GLOBE: (f32, f32) = (0.0, 21.0);
const TABLE: (f32, f32) = (0.0, 27.2);
/// The great globe's radius.
const GLOBE_R: f32 = 0.82;
const BRASS_RGBA: [f32; 4] = [0.62, 0.45, 0.16, 1.0];
const SEPIA: [f32; 3] = [0.22, 0.13, 0.06];

pub(super) fn furnish(lib: &mut Library, frame: &RoomFrame, rng: &mut StdRng, titles: &mut HashSet<String>) {
    walls(lib, frame);
    shelves(lib, frame, rng, titles);
    cornice_globes(lib, frame);
    rack(lib, frame);
    press(lib, frame);
    compass_rose(lib, frame);
    portolan(lib, frame);
    globe(lib, frame);
    table(lib, frame);
    ship(lib, frame);
}

/// A double case's two faces as (the one facing `dir`, the other).
fn facing(faces: [(Vec3, Vec3); 2], dir: Vec3) -> ((Vec3, Vec3), (Vec3, Vec3)) {
    if faces[0].1.dot(dir) > 0.0 {
        (faces[0], faces[1])
    } else {
        (faces[1], faces[0])
    }
}

/// Every category's cases. Down each side wall three alcoves of five faces: the
/// near divider's side, the back case, the far divider's side (the last alcove's far
/// side is the far wall), read round from the mouth. Then the middle of the far wall,
/// and the near wall right of the door.
fn shelves(lib: &mut Library, f: &RoomFrame, rng: &mut StdRng, titles: &mut HashSet<String>) {
    let (out, across) = (f.out(), f.across());
    let along_a = !f.out_along_x();
    let far: Vec<(Vec3, Vec3)> = (0..9)
        .map(|k| lib.wall_bookcase(f.at(-10.8 + 2.7 * k as f32, RoomFrame::O_FAR, 0.0), -out))
        .collect();
    let near: Vec<(Vec3, Vec3)> = (0..5)
        .map(|k| lib.wall_bookcase(f.at(0.65 + 2.7 * k as f32, RoomFrame::O_NEAR, 0.0), out))
        .collect();
    // Each side's alcoves, in order from the door's end.
    let mut alcoves: Vec<Vec<Vec<(Vec3, Vec3)>>> = Vec::new();
    for s in [-1.0f32, 1.0] {
        // Faces looking outward (+o) and inward (-o) of each divider.
        let mut up: Vec<Vec<(Vec3, Vec3)>> = Vec::new();
        let mut down: Vec<Vec<(Vec3, Vec3)>> = Vec::new();
        up.push(
            UNITS
                .iter()
                .map(|&a| lib.wall_bookcase(f.at(s * a, RACK_BACK, 0.0), out))
                .collect(),
        );
        for &o in &DIVIDERS[1..] {
            let (mut u, mut d) = (Vec::new(), Vec::new());
            for &a in &UNITS {
                let (p, q) = facing(lib.bookcase(f.at(s * a, o, 0.0), along_a), out);
                u.push(p);
                d.push(q);
            }
            up.push(u);
            down.push(d);
        }
        let corner = if s < 0.0 { far[..2].to_vec() } else { far[7..].to_vec() };
        down.push(corner);
        let side: Vec<Vec<(Vec3, Vec3)>> = (0..3)
            .map(|i| {
                let back = lib.wall_bookcase(f.at(s * RoomFrame::A_HALF, BACKS[i], 0.0), -across * s);
                // Facing the back, the alcove's left is toward +o on the right side of
                // the room and toward -o on the left.
                let (first, last) = if s < 0.0 {
                    (up[i].clone(), down[i].clone())
                } else {
                    (down[i].clone(), up[i].clone())
                };
                [left_to_right(first), vec![back], left_to_right(last)].concat()
            })
            .collect();
        alcoves.push(side);
    }
    let cats: Vec<usize> = f.categories.clone().collect();
    let [left, right] = [&alcoves[0], &alcoves[1]];
    let order: [Vec<(Vec3, Vec3)>; 8] = [
        left[0].clone(),
        left[1].clone(),
        left[2].clone(),
        left_to_right(far[2..7].to_vec()),
        right[2].clone(),
        right[1].clone(),
        right[0].clone(),
        left_to_right(near),
    ];
    for (cat, faces) in cats.into_iter().zip(order) {
        lib.add_category(rng, cat, &faces, titles);
    }
}

/// A little globe on a turned brass stand, in its meridian, that rises on the cornice
/// beside each category's sign once the category is finished, then kindles and turns
/// (the sign hangs over the middle of the category's cases).
fn cornice_globes(lib: &mut Library, f: &RoomFrame) {
    let (r, tall) = (0.15, 0.2);
    let stand = [
        (0.0, 0.0),
        (0.08, 0.0),
        (0.08, 0.016),
        (0.048, 0.04),
        (0.024, 0.07),
        (0.034, 0.13),
        (0.016, 0.175),
        (0.016, tall),
        (0.0, tall),
    ];
    let stand = lib.shape(Mesh::lathe(&stand.map(Vec2::from), 24));
    let meridian = lib.shape(Mesh::ring(&circle(r + 0.022, 48), &circle(r + 0.01, 48), 0.014));
    let ball = lib.shape(Mesh::sphere(24));
    let lands = lib.shape(lands_of_the_globe(GLOBE_R).0).scaled(r / GLOBE_R);
    for cat in f.categories.clone() {
        let faces: Vec<usize> = lib.faces_of(cat).collect();
        let face = &lib.faces[faces[faces.len() / 2]];
        let (turn, fin) = (face.rot(), Finish::Category(cat));
        let base = face.center + face.right * 1.3 - face.normal * 0.22 + Vec3::Y * (UNIT_H + 0.13);
        let c = base + Vec3::Y * (tall + r);
        let tilt = turn * Quat::from_rotation_z(0.41);
        let rises = Awaits::new(
            fin,
            Change::Arrives {
                from: Vec3::ZERO,
                grow: 0.0,
            },
        )
        .after(0.6)
        .over(1.6);
        let stood = lib.waiting(
            base,
            rises,
            [
                stand.at(base, turn, kind::METAL, BRASS_RGBA),
                meridian.inst(c, tilt * Quat::from_rotation_y(FRAC_PI_2), kind::METAL, BRASS_RGBA),
            ],
        );
        let spin = Motion::Spin {
            axis: tilt * Vec3::Y,
            rate: TAU / 40.0,
        };
        let turning = lib.mover(c, spin, 0.0, Some(stood));
        let kindles = Awaits::new(fin, Change::Kindles { dim: 0.3 }).after(2.0).over(2.5);
        lib.awaiting(turning, kindles.still());
        // Brighter than the great globe's, to be seen up there.
        let sea = [0.02, 0.1, 0.2, 1.0];
        lib.moving(
            turning,
            ball.sized(Vec3::splat(2.0 * r)).inst(c, tilt, kind::CRYSTAL, sea),
        );
        lib.moving(turning, lands.at(c, tilt, kind::CRYSTAL, [0.34, 0.31, 0.17, 0.3]));
    }
}

/// Stone piers between the alcoves rising to beams across the ceiling, windows high
/// in the alcoves and the far corners, panelling and sconces where the walls are
/// bare, and maps hung over the cases.
fn walls(lib: &mut Library, f: &RoomFrame) {
    let h = RoomFrame::HEIGHT;
    let ah = RoomFrame::A_HALF;
    let (near, far) = (RoomFrame::O_NEAR, RoomFrame::O_FAR);
    let pale = [0.46, 0.43, 0.38];
    for s in [-1.0f32, 1.0] {
        for &o in &DIVIDERS {
            // Wide enough to take the meeting cornices of a divider and its neighbours.
            let (lo, hi) = f.boxed(s * 12.2, s * ah, o - 0.55, o + 0.55, 0.0, h);
            lib.solid(Inst::minmax(lo, hi, kind::STONE, pale), Stops::ALL);
        }
        for &o in &BACKS {
            window(lib, Spot::new(f, s * ah, o, -s * FRAC_PI_2), 1.3);
        }
        window(lib, Spot::new(f, s * 9.45, far, 0.0), 1.6);
        // The bare wall by the door, panelled, with a sconce.
        let t = 0.07;
        lib.wainscot(f.y, f.rect(s * ah, s * (ah - t), near, RACK_FRONT), f.side.across * -s);
        lib.sconce(f.at(s * (ah - 0.15), 17.0, 2.6), -f.across() * s);
    }
    let d = f.door + RoomFrame::DOOR_HALF + 0.3;
    lib.wainscot(f.y, f.rect(d, -0.75, near, near + 0.07), f.side.out);
    for &o in &[16.9, DIVIDERS[0], DIVIDERS[1], DIVIDERS[2], 30.6] {
        slab(
            lib,
            f,
            (-ah, ah),
            (o - 0.13, o + 0.13),
            (h - 0.3, h),
            kind::WOOD,
            [0.11, 0.055, 0.025],
        );
    }
    // Moonlight in at the right-hand windows, slanting down into the alcoves.
    for &o in &BACKS {
        let c = f.at(ah - 0.1, o, 4.5);
        let beam = (-f.across() * 1.0 - Vec3::Y * 0.75 + f.out() * 0.15).normalize();
        let len = 6.5;
        lib.static_trans.push(Inst::new(
            c + beam * len * 0.5,
            Quat::from_rotation_arc(Vec3::Y, beam),
            Vec3::new(1.1, len, 1.1),
            kind::SHAFT,
            [0.35, 0.45, 0.9, 0.035],
            0,
        ));
    }
    for s in [-1.0f32, 1.0] {
        lib.light(
            f.at(s * 10.5, BACKS[1], 4.0),
            9.0,
            [0.45, 0.55, 1.0],
            0.6,
            LightKind::Static,
        );
    }
    // Maps: two over the middle of the far wall (the category's sign hangs between),
    // two over the near cases, and a great sea chart beside the door.
    for (i, a) in [-4.3f32, 4.3].into_iter().enumerate() {
        wall_map(lib, Spot::new(f, a, far, 0.0), (2.6, 1.5), 4.45, i as u64);
    }
    for (i, a) in [2.0f32, 10.1].into_iter().enumerate() {
        wall_map(lib, Spot::new(f, a, near, PI), (2.2, 1.3), 4.35, 2 + i as u64);
    }
    wall_map(lib, Spot::new(f, -4.7, near, PI), (3.6, 1.9), 2.3, 4);
}

/// A tall moonlit window high in a wall, `w` wide, with a stone surround; `at` is on
/// the wall's face, facing into the room.
fn window(lib: &mut Library, at: Spot, w: f32) {
    let (y0, y1) = (3.75, 5.25);
    let stone = [0.46, 0.43, 0.38, 1.0];
    let glass = [0.32, 0.42, 0.85, 1.1];
    at.part(
        lib,
        Vec3::new(0.0, (y0 + y1) * 0.5, -0.02),
        Vec3::new(w, y1 - y0, 0.08),
        Quat::IDENTITY,
        kind::GLASS,
        glass,
    );
    // Sill and lintel, and the jambs between them.
    for y in [y0 - 0.06, y1 + 0.06] {
        at.part(
            lib,
            Vec3::new(0.0, y, 0.06),
            Vec3::new(w + 0.36, 0.12, 0.12),
            Quat::IDENTITY,
            kind::STONE,
            stone,
        );
    }
    for x in [-1.0f32, 1.0] {
        at.part(
            lib,
            Vec3::new(x * (w * 0.5 + 0.08), (y0 + y1) * 0.5, 0.05),
            Vec3::new(0.16, y1 - y0, 0.1),
            Quat::IDENTITY,
            kind::STONE,
            stone,
        );
    }
}

/// A framed map `size` wide and high, its middle `y` up the wall at `at` (on the
/// wall's face, facing into the room): a sheet inked as a map, and drawn boldly over
/// it (to read from across the room) a coast or two, lines of latitude, a route.
fn wall_map(lib: &mut Library, at: Spot, (w, h): (f32, f32), y: f32, seed: u64) {
    let frame = rgba([0.1, 0.05, 0.022], 1.0);
    let bar = 0.07;
    for s in [-1.0f32, 1.0] {
        at.part(
            lib,
            Vec3::new(0.0, y + s * (h * 0.5 + bar * 0.5), 0.035),
            Vec3::new(w + 2.0 * bar, bar, 0.07),
            Quat::IDENTITY,
            kind::WOOD,
            frame,
        );
        at.part(
            lib,
            Vec3::new(s * (w * 0.5 + bar * 0.5), y, 0.035),
            Vec3::new(bar, h, 0.07),
            Quat::IDENTITY,
            kind::WOOD,
            frame,
        );
    }
    let mut sheet = Inst::new(
        at.at + at.q * Vec3::new(0.0, y, 0.029),
        at.q,
        Vec3::new(w, h, 0.012),
        kind::PARCHMENT,
        [0.78, 0.68, 0.48, 1.0],
        0,
    );
    sheet.param = 1;
    lib.decor(sheet);
    let z = 0.037;
    let ink = rgba(SEPIA, 1.0);
    for k in 1..4 {
        let yy = y - h * 0.5 + h * k as f32 / 4.0;
        at.part(
            lib,
            Vec3::new(0.0, yy, z - 0.002),
            Vec3::new(w * 0.94, 0.008, 0.004),
            Quat::IDENTITY,
            kind::PLAIN,
            [0.45, 0.36, 0.24, 1.0],
        );
    }
    let mut r = StdRng::seed_from_u64(0x4d61_7073 ^ seed);
    let blobs = if w > 3.0 { 3 } else { 2 };
    for b in 0..blobs {
        let cx = (b as f32 + 0.5) / blobs as f32 * w - w * 0.5 + r.gen_range(-0.15..0.15) * w / blobs as f32;
        let cy = y + r.gen_range(-0.15..0.15) * h;
        let rad = Vec2::new(w / blobs as f32 * 0.32, h * 0.3);
        let n = 9;
        let pts: Vec<Vec2> = (0..n)
            .map(|i| {
                let t = i as f32 / n as f32 * TAU;
                let k = r.gen_range(0.65..1.15);
                Vec2::new(cx + libm::cosf(t) * rad.x * k, cy + libm::sinf(t) * rad.y * k)
            })
            .collect();
        // The strokes overlap at their joints, so they stand out from the sheet at three
        // depths 2 mm apart in turn, and no two that meet are at one depth (nine of
        // them, so neither are the last and the first).
        for i in 0..n {
            stroke(lib, &at, pts[i], pts[(i + 1) % n], z + 0.002 * (i % 3) as f32, ink);
        }
    }
    // A dotted route between the coasts, over them.
    let (p, q) = (Vec2::new(-w * 0.35, y - h * 0.3), Vec2::new(w * 0.35, y + h * 0.25));
    for i in 0..6 {
        let t = (i as f32 + 0.25) / 6.0;
        stroke(
            lib,
            &at,
            p.lerp(q, t),
            p.lerp(q, t + 0.08),
            z + 0.006,
            [0.55, 0.1, 0.06, 1.0],
        );
    }
}

/// An inked line on a map hanging at `at`, from `p` to `q` (across, up).
fn stroke(lib: &mut Library, at: &Spot, p: Vec2, q: Vec2, z: f32, ink: [f32; 4]) {
    let d = q - p;
    let mid = (p + q) * 0.5;
    at.part(
        lib,
        Vec3::new(mid.x, mid.y, z),
        Vec3::new(d.length() + 0.012, 0.012, 0.004),
        Quat::from_rotation_z(libm::atan2f(d.y, d.x)),
        kind::PLAIN,
        ink,
    );
}

/// The span `x0..x1` of |a| on side `s`, as an `a` range.
fn span(s: f32, x0: f32, x1: f32) -> (f32, f32) {
    ((s * x0).min(s * x1), (s * x0).max(s * x1))
}

/// A rack of pigeonholes stacked with rolled maps on the back of the left first
/// divider, facing the door.
fn rack(lib: &mut Library, f: &RoomFrame) {
    let s = -1.0;
    let (a0, a1) = (INNER + 0.04, 12.2f32);
    let (o0, o1) = (RACK_FRONT, RACK_BACK);
    let top = 2.3;
    let wood = [0.13, 0.065, 0.03];
    guard(lib, f, span(s, a0, a1), (o0, o1), top);
    slab(
        lib,
        f,
        span(s, a0, a1),
        (o0, o1),
        (top - 0.05, top),
        kind::WOOD,
        [0.16, 0.08, 0.035],
    );
    slab(
        lib,
        f,
        span(s, a0 + 0.05, a1 - 0.05),
        (o0 + 0.02, o1),
        (0.0, 0.1),
        kind::WOOD,
        [0.1, 0.05, 0.022],
    );
    for x in [a0, a1 - 0.05] {
        slab(
            lib,
            f,
            span(s, x, x + 0.05),
            (o0 + 0.02, o1),
            (0.0, top - 0.05),
            kind::WOOD,
            wood,
        );
    }
    let (cols, rows) = (6, 4);
    let cw = (a1 - a0 - 0.1) / cols as f32;
    let rh = (top - 0.15) / rows as f32;
    for k in 1..rows {
        let y = 0.1 + k as f32 * rh;
        slab(
            lib,
            f,
            span(s, a0 + 0.05, a1 - 0.05),
            (o0 + 0.02, o1),
            (y - 0.015, y + 0.015),
            kind::WOOD,
            wood,
        );
    }
    for k in 1..cols {
        let x = a0 + 0.05 + k as f32 * cw;
        slab(
            lib,
            f,
            span(s, x - 0.015, x + 0.015),
            (o0 + 0.03, o1),
            (0.1, top - 0.05),
            kind::WOOD,
            wood,
        );
    }
    let tints = [
        [0.62, 0.52, 0.36],
        [0.55, 0.45, 0.3],
        [0.66, 0.58, 0.42],
        [0.5, 0.5, 0.42],
        [0.6, 0.48, 0.33],
    ];
    let mut r = StdRng::seed_from_u64(0x5261_636b);
    let roll = lib.shape(Mesh::cylinder(12));
    // Each pigeonhole a little pyramid of rolls lying end on, their turns showing.
    for col in 0..cols {
        for row in 0..rows {
            let x0 = a0 + 0.05 + col as f32 * cw + 0.03;
            let y0 = 0.1 + row as f32 * rh + 0.015;
            let d = r.gen_range(0.11..0.135f32);
            let n = r.gen_range(2..=((cw - 0.06) / d) as usize);
            for (tier, count) in [n, n - 1].into_iter().enumerate() {
                for i in 0..count {
                    let x = x0 + d * (0.5 + i as f32 + tier as f32 * 0.5);
                    let y = y0 + tier as f32 * d * 0.86;
                    let len = r.gen_range(0.36..0.47f32);
                    let c = f.at(s * x, o1 - 0.02 - len * 0.5, y + d * 0.5);
                    let end_on = Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_y(r.gen_range(-1.0..1.0));
                    lib.decor(roll.sized(Vec3::new(d * 0.95, len, d * 0.95)).inst(
                        c,
                        f.turn() * end_on,
                        kind::PARCHMENT,
                        rgba(tints[r.gen_range(0..tints.len())], 1.0),
                    ));
                }
            }
        }
    }
}

/// A press of wide shallow map drawers on the back of the right first divider, facing
/// the door, with charts left lying on it.
fn press(lib: &mut Library, f: &RoomFrame) {
    let s = 1.0;
    let (a0, a1) = (INNER + 0.04, 12.2f32);
    let (o0, o1) = (RACK_FRONT, RACK_BACK);
    let top = 1.95;
    guard(lib, f, span(s, a0, a1), (o0, o1), top);
    slab(
        lib,
        f,
        span(s, a0 - 0.03, a1),
        (o0 - 0.03, o1),
        (top - 0.05, top),
        kind::WOOD,
        WALNUT,
    );
    slab(
        lib,
        f,
        span(s, a0, a1),
        (o0 + 0.03, o1),
        (0.0, top - 0.05),
        kind::WOOD,
        [0.11, 0.055, 0.025],
    );
    let rows = 7;
    let rh = (top - 0.17) / rows as f32;
    let cw = (a1 - a0 - 0.15) / 2.0;
    for col in 0..2 {
        let x0 = a0 + 0.05 + col as f32 * (cw + 0.05);
        for row in 0..rows {
            let y0 = 0.1 + row as f32 * rh;
            slab(
                lib,
                f,
                span(s, x0, x0 + cw),
                (o0, o0 + 0.03),
                (y0 + 0.01, y0 + rh - 0.01),
                kind::WOOD,
                [0.15, 0.075, 0.033],
            );
            let xm = x0 + cw * 0.5;
            let ym = y0 + rh * 0.5;
            slab(
                lib,
                f,
                span(s, xm - 0.12, xm + 0.12),
                (o0 - 0.03, o0),
                (ym - 0.015, ym + 0.015),
                kind::METAL,
                [0.62, 0.45, 0.16],
            );
        }
    }
    wall_map(lib, Spot::new(f, s * 9.58, RACK_BACK, 0.0), (3.8, 0.8), 2.62, 5);
    // Charts left out on top: a loose sheet or two and a few rolls.
    let lay = Spot {
        at: f.at(s * 9.6, (o0 + o1) * 0.5, top),
        q: f.turn() * Quat::from_rotation_y(0.06),
    };
    lay.part(
        lib,
        Vec3::Y * 0.004,
        Vec3::new(1.1, 0.008, 0.36),
        Quat::IDENTITY,
        kind::PARCHMENT,
        [0.74, 0.64, 0.45, 1.0],
    );
    lay.part(
        lib,
        Vec3::new(0.25, 0.011, 0.02),
        Vec3::new(0.8, 0.006, 0.3),
        Quat::from_rotation_y(-0.2),
        kind::PARCHMENT,
        [0.8, 0.72, 0.52, 1.0],
    );
    // Two side by side, the third in the groove on top of them.
    let roll = lib.shape(Mesh::cylinder(16));
    for (i, (o, y)) in [(0.12f32, 0.04f32), (0.22, 0.04), (0.17, 0.102)]
        .into_iter()
        .enumerate()
    {
        let c = f.at(s * (8.0 + i as f32 * 0.03), o0 + o, top + y);
        lib.decor(roll.sized(Vec3::new(0.08, 0.95 - i as f32 * 0.1, 0.08)).inst(
            c,
            f.turn() * Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(i as f32),
            kind::PARCHMENT,
            [0.66, 0.56, 0.4, 1.0],
        ));
    }
}

/// A compass rose inlaid in the floor round the globe: two brass rings, and the eight
/// points of the winds, each split down its middle into a bright half and a dark.
fn compass_rose(lib: &mut Library, f: &RoomFrame) {
    let spot = Spot::new(f, GLOBE.0, GLOBE.1, 0.0);
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    for (r, h) in [(2.75f32, 0.004f32), (2.5, 0.005)] {
        let ring = lib.shape(Mesh::ring(&circle(r + 0.025, 96), &circle(r - 0.025, 96), h));
        lib.decor(ring.inst(spot.at + Vec3::Y * (h * 0.5), spot.q * flat, kind::METAL, BRASS_RGBA));
    }
    let (mut bright, mut dark) = (Mesh::default(), Mesh::default());
    for k in 0..8 {
        let t = k as f32 / 8.0 * TAU;
        // The cardinal points stand a hair above the others where they cross.
        let (len, half, h) = if k % 2 == 0 {
            (3.3f32, 0.34f32, 0.006f32)
        } else {
            (2.3, 0.22, 0.004)
        };
        let dir = Vec2::from_angle(t);
        let waist = dir * (len * 0.2);
        for (e, half_point) in [(1.0f32, &mut bright), (-1.0, &mut dark)] {
            let outline = [Vec2::ZERO, dir * len, waist + dir.perp() * half * e];
            half_point.add(&Mesh::prism(&outline, h), Vec3::Y * (h * 0.5), flat, Vec3::ONE);
        }
    }
    let bright = lib.shape(bright);
    lib.decor(bright.at(spot.at, spot.q, kind::METAL, BRASS_RGBA));
    let dark = lib.shape(dark);
    lib.decor(dark.at(spot.at, spot.q, kind::METAL, [0.3, 0.2, 0.08, 1.0]));
}

/// The chart floor once the room is finished, laid out as a portolan chart: rhumb
/// lines from the compass rose out to a ring of sixteen little roses, and from rose to
/// rose across the ring. They spread out from under the globe glowing and settle into
/// brass inlay (the glow sinking into the floor), and the little roses kindle, glints
/// rising from each in turn round the ring. Flat on the floor, under 3 mm, so loose
/// books lie over it.
fn portolan(lib: &mut Library, f: &RoomFrame) {
    const REACH: f32 = 5.0;
    let fin = Finish::Room(f.dept);
    let spot = Spot::new(f, GLOBE.0, GLOBE.1, 0.0);
    let points: Vec<Vec2> = (0..16)
        .map(|k| Vec2::from_angle(k as f32 / 16.0 * TAU) * REACH)
        .collect();
    // The lines, `h` thick from the floor up: out from the rose's ring, and from each
    // point five on round the ring, which passes just outside the rose.
    let web = |h: f32| {
        let (mut m, cube) = (Mesh::default(), Mesh::cube());
        let mut line = |p: Vec2, q: Vec2, w: f32| {
            let (d, mid) = (q - p, (p + q) * 0.5);
            let turn = Quat::from_rotation_y(-libm::atan2f(d.y, d.x));
            m.add(
                &cube,
                Vec3::new(mid.x, h * 0.5, mid.y),
                turn,
                Vec3::new(d.length(), h, w),
            );
        };
        for k in 0..16 {
            line(points[k] * (2.8 / REACH), points[k], 0.024);
            line(points[k], points[(k + 5) % 16], 0.018);
        }
        let ring = Mesh::ring(&circle(REACH + 0.02, 128), &circle(REACH - 0.02, 128), h);
        m.add(&ring, Vec3::Y * (h * 0.5), Quat::from_rotation_x(FRAC_PI_2), Vec3::ONE);
        m
    };
    let spreads = Awaits::new(
        fin,
        Change::Arrives {
            from: Vec3::ZERO,
            grow: 0.0,
        },
    )
    .after(0.5)
    .over(4.0);
    let inlay = lib.shape(web(0.0018));
    let brass = lib.waiting(spot.at, spreads, [inlay.at(spot.at, spot.q, kind::METAL, BRASS_RGBA)]);
    // The little roses, riding the inlay as it spreads, kindling as it comes to rest.
    let mut roses = Mesh::default();
    for p in &points {
        let star: Vec<Vec2> = (0..16)
            .map(|k| {
                let r = match k % 4 {
                    0 => 0.3,
                    2 => 0.19,
                    _ => 0.06,
                };
                Vec2::from_angle(k as f32 / 16.0 * TAU) * r
            })
            .collect();
        let flat = Quat::from_rotation_x(FRAC_PI_2);
        roses.add(
            &Mesh::prism(&star, 0.0026),
            Vec3::new(p.x, 0.0013, p.y),
            flat,
            Vec3::ONE,
        );
    }
    let roses = lib.shape(roses);
    let kindle = lib.mover(spot.at, Motion::Still, 0.0, Some(brass));
    lib.awaiting(
        kindle,
        Awaits::new(fin, Change::Kindles { dim: 0.12 }).after(4.0).over(2.0),
    );
    lib.moving(
        kindle,
        roses.at(spot.at, spot.q, kind::EMISSIVE, [1.0, 0.62, 0.24, 0.45]),
    );
    for (k, p) in points.iter().enumerate() {
        let at = spot.at + spot.q * Vec3::new(p.x, 0.05, p.y);
        lib.sparks(Sparks {
            delay: 4.0 + k as f32 * 0.12,
            lasts: Some(0.8),
            rate: 25.0,
            spread: Vec3::new(0.15, 0.02, 0.15),
            vel: Vec3::Y * 0.6,
            jitter: Vec3::new(0.3, 0.3, 0.3),
            ..Sparks::burst(fin, at)
        });
    }
    // The glow over the inlay: spreading with it, then sinking through the floor
    // (and only then gone, unseen).
    let gone = Change::Shifts {
        by: Vec3::ZERO,
        turn: Quat::IDENTITY,
        scale: 0.0,
    };
    let vanish = lib.waiting(spot.at, Awaits::new(fin, gone).after(10.5).over(0.1), []);
    let sinks = Change::Shifts {
        by: Vec3::Y * -0.006,
        turn: Quat::IDENTITY,
        scale: 1.0,
    };
    let sink = lib.mover(spot.at, Motion::Still, 0.0, Some(vanish));
    lib.awaiting(sink, Awaits::new(fin, sinks).after(6.5).over(3.5));
    let glow = lib.shape(web(0.001));
    let glowing = lib.mover(spot.at, Motion::Still, 0.0, Some(sink));
    lib.awaiting(glowing, spreads);
    lib.moving(
        glowing,
        glow.at(
            spot.at + Vec3::Y * 0.0019,
            spot.q,
            kind::EMISSIVE,
            [1.0, 0.64, 0.26, 1.3],
        ),
    );
}

/// The great globe on its stand over the compass rose, turning slowly on its tilted
/// axis in the meridian ring: seas that glow faintly from within, lands and ice caps
/// standing a little proud of them, a brass horizon on four curved legs.
fn globe(lib: &mut Library, f: &RoomFrame) {
    let spot = Spot::new(f, GLOBE.0, GLOBE.1, 0.0);
    let (gx, go) = GLOBE;
    guard(lib, f, (gx - 1.05, gx + 1.05), (go - 1.05, go + 1.05), 2.45);
    let dark = rgba([0.09, 0.045, 0.02], 1.0);
    let wood = rgba(WALNUT, 1.0);
    let foot = [
        (0.0, 0.0),
        (0.64, 0.0),
        (0.64, 0.05),
        (0.6, 0.08),
        (0.5, 0.1),
        (0.46, 0.1),
        (0.46, 0.14),
        (0.42, 0.18),
        (0.0, 0.18),
    ];
    let foot = lib.shape(Mesh::lathe(&foot.map(Vec2::from), 64));
    lib.decor(foot.at(spot.at, spot.q, kind::WOOD, dark));
    let column = [
        (0.0, 0.0),
        (0.1, 0.0),
        (0.1, 0.04),
        (0.07, 0.06),
        (0.06, 0.12),
        (0.085, 0.2),
        (0.07, 0.3),
        (0.045, 0.36),
        (0.06, 0.4),
        (0.06, 0.44),
        (0.0, 0.44),
    ];
    let column = lib.shape(Mesh::lathe(&column.map(Vec2::from), 32));
    lib.decor(column.at(spot.at + Vec3::Y * 0.18, spot.q, kind::WOOD, wood));
    let hc = 1.5;
    let r = GLOBE_R;
    // Legs from the foot out to the horizon, bowed outward at the knee.
    let leg: Vec<Vec3> = (0..=12)
        .map(|k| {
            let s = k as f32 / 12.0;
            let out = 0.51 + 0.42 * s + 0.07 * libm::sinf(s * PI);
            Vec3::new(out, 0.18 + (hc - 0.21) * s, 0.0)
        })
        .collect();
    let leg = lib.shape(Mesh::sweep(&leg, &[0.045, 0.03, 0.035], &circle(1.0, 10), true));
    for k in 0..4 {
        let turn = Quat::from_rotation_y(-(FRAC_PI_4 + k as f32 * FRAC_PI_2));
        lib.decor(leg.at(spot.at, spot.q * turn, kind::WOOD, wood));
    }
    let centre = spot.at + Vec3::Y * hc;
    let horizon = lib.shape(Mesh::ring(&circle(1.045, 64), &circle(0.915, 64), 0.035));
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    lib.decor(horizon.inst(centre, spot.q * flat, kind::METAL, BRASS_RGBA));
    // The meridian stands round the axis, tilted as the earth's is.
    let tilt = spot.q * Quat::from_rotation_z(0.41);
    let meridian = lib.shape(Mesh::ring(&circle(0.975, 64), &circle(0.925, 64), 0.06));
    lib.decor(meridian.inst(centre, tilt, kind::METAL, BRASS_RGBA));
    let rod = lib.shape(Mesh::cylinder(12));
    let rod_between = |p: Vec3, q: Vec3, d: f32| {
        let v = q - p;
        rod.sized(Vec3::new(d, v.length(), d)).inst(
            (p + q) * 0.5,
            Quat::from_rotation_arc(Vec3::Y, v.normalize()),
            kind::METAL,
            BRASS_RGBA,
        )
    };
    lib.decor(rod_between(
        spot.at + Vec3::Y * 0.6,
        centre + tilt * Vec3::new(0.0, -0.96, 0.0),
        0.05,
    ));
    for p in [-1.0f32, 1.0] {
        lib.decor(rod_between(
            centre + tilt * (Vec3::Y * p * (r - 0.02)),
            centre + tilt * (Vec3::Y * p * 0.95),
            0.045,
        ));
    }
    // The ball and what stands on it, turning once in two minutes. Spun by hand it
    // whirrs round on its bearings, slowing to its own pace again, and its seas
    // brighten as it goes.
    let axis = tilt * Vec3::Y;
    let m = lib.mover(
        centre,
        Motion::Spin {
            axis,
            rate: TAU / 120.0,
        },
        0.0,
        None,
    );
    // All of it is touched, stand, ring and ball: its guard keeps books out of it.
    let (lo, hi) = f.boxed(gx - 1.05, gx + 1.05, go - 1.05, go + 1.05, 0.0, 2.45);
    let spun = lib.touchable(Touchable::new("The great globe", (lo + hi) * 0.5, hi - lo));
    let spin = Kick::Spin {
        axis,
        angle: 1.5 * TAU,
        secs: 8.0,
    };
    lib.reacting(m, Reacts::new(spun, spin));
    lib.cue(Cue::new(When::Touched(spun), Sfx::Whirr, centre, 0.5));
    let seas = lib.mover(centre, Motion::Still, 0.0, Some(m));
    lib.reacting(seas, Reacts::new(spun, Kick::Flares { glow: 1.8, secs: 6.0 }));
    let ball = lib.shape(Mesh::sphere(64));
    lib.moving(
        seas,
        ball.sized(Vec3::splat(2.0 * r))
            .inst(centre, tilt, kind::CRYSTAL, [0.015, 0.07, 0.13, 0.45]),
    );
    let (lands, ice) = lands_of_the_globe(r);
    let lands = lib.shape(lands);
    lib.moving(seas, lands.at(centre, tilt, kind::CRYSTAL, [0.34, 0.31, 0.17, 0.15]));
    let ice = lib.shape(ice);
    lib.moving(seas, ice.at(centre, tilt, kind::CRYSTAL, [0.62, 0.66, 0.66, 0.2]));
    // Once the room is finished its lines rise out of the seas (from inside the ball)
    // and turn with it, a warm light comes up over it, and motes drift about it.
    let fin = Finish::Room(f.dept);
    let rise = Change::Arrives {
        from: Vec3::ZERO,
        grow: 0.95,
    };
    let lines = lib.mover(centre, Motion::Still, 0.0, Some(m));
    lib.awaiting(lines, Awaits::new(fin, rise).after(1.0).over(3.5));
    let graticule = lib.shape(graticule(r + 0.016, 0.007));
    lib.moving(lines, graticule.at(centre, tilt, kind::EMISSIVE, [1.0, 0.6, 0.22, 0.6]));
    let over = centre + Vec3::Y * 1.2;
    let lamp = lib.waiting(
        over,
        Awaits::new(fin, Change::Kindles { dim: 0.0 }).after(1.5).over(4.0),
        [],
    );
    lib.light_riding(lamp, over, 6.5, [1.0, 0.78, 0.5], 0.8, LightKind::Static);
    lib.sparks(Sparks {
        delay: 1.0,
        lasts: Some(3.0),
        rate: 45.0,
        spread: Vec3::splat(0.75),
        ..Sparks::burst(fin, centre)
    });
    lib.sparks(Sparks::motes(fin, centre + Vec3::Y * 0.4, Vec3::new(1.6, 1.0, 1.6)));
    lib.cue(Cue::new(fin, Sfx::Veil, centre, 0.5).after(1.0));
}

/// The globe's lines of latitude and longitude on a ball of radius `r` about the
/// origin, its axis up y: six great circles through the poles, the equator, the
/// tropics and the polar circles, each a round wire `w` thick.
fn graticule(r: f32, w: f32) -> Mesh {
    let wire = |rad: f32| Mesh::torus(w / rad, 96, 6);
    let mut m = Mesh::default();
    let meridian = wire(r);
    for k in 0..6 {
        let turn = Quat::from_rotation_y(k as f32 / 6.0 * PI) * Quat::from_rotation_x(FRAC_PI_2);
        m.add(&meridian, Vec3::ZERO, turn, Vec3::splat(r));
    }
    for lat in [0.0f32, 0.409, -0.409, 1.162, -1.162] {
        let rad = r * libm::cosf(lat);
        m.add(
            &wire(rad),
            Vec3::Y * (r * libm::sinf(lat)),
            Quat::IDENTITY,
            Vec3::splat(rad),
        );
    }
    m
}

/// The globe's lands and its ice caps, on a ball of radius `r` about the origin with
/// its axis up y: patches of its surface with ragged coasts, standing a few
/// millimetres proud of the sea (each land a hair higher than the last, so none fight
/// where they meet).
fn lands_of_the_globe(r: f32) -> (Mesh, Mesh) {
    // Latitude, longitude, and how far a land reaches (radians).
    const LANDS: [(f32, f32, f32); 7] = [
        (0.75, 0.2, 0.42),
        (0.05, 0.75, 0.36),
        (-0.55, 0.45, 0.28),
        (0.55, 2.3, 0.55),
        (-0.35, 2.95, 0.3),
        (0.3, 4.3, 0.34),
        (-0.6, 5.1, 0.3),
    ];
    let (mut lands, mut ice) = (Mesh::default(), Mesh::default());
    for (k, &(lat, lon, size)) in LANDS.iter().enumerate() {
        let c = Vec3::new(
            libm::cosf(lat) * libm::cosf(lon),
            libm::sinf(lat),
            libm::cosf(lat) * libm::sinf(lon),
        );
        let coast = ragged(0x476c_6f62 ^ k as u64, size, 0.3);
        patch(&mut lands, r, 0.005 + 0.001 * k as f32, c, coast);
    }
    for (k, pole) in [Vec3::Y, -Vec3::Y].into_iter().enumerate() {
        let coast = ragged(0x4963_6563 ^ k as u64, 0.3, 0.2);
        patch(&mut ice, r, 0.004, pole, coast);
    }
    (lands, ice)
}

/// A ragged outline round a point: how far it reaches at each bearing, about `size`
/// and varying by up to about `rough` of it, from seed `seed`.
fn ragged(seed: u64, size: f32, rough: f32) -> impl Fn(f32) -> f32 {
    let mut r = StdRng::seed_from_u64(seed);
    let waves = [(2.0f32, 1.0f32), (3.0, 0.7), (5.0, 0.4), (8.0, 0.2)]
        .map(|(n, amp)| (n, amp * r.gen_range(0.5..1.0f32), r.gen_range(0.0..TAU)));
    move |b: f32| {
        let w: f32 = waves.iter().map(|&(n, amp, ph)| amp * libm::sinf(n * b + ph)).sum();
        size * (1.0 + rough * w / 1.5)
    }
}

/// A patch of a ball of radius `r` round the direction `centre`, reaching `reach(bearing)`
/// radians from it, standing `rise` proud of the ball, with a little cliff round its
/// edge; added to `m`.
fn patch(m: &mut Mesh, r: f32, rise: f32, centre: Vec3, reach: impl Fn(f32) -> f32) {
    let (spokes, rings) = (64usize, 6usize);
    let e1 = centre.any_orthonormal_vector();
    let e2 = centre.cross(e1);
    let dir = |b: f32, d: f32| {
        let t = e1 * libm::cosf(b) + e2 * libm::sinf(b);
        centre * libm::cosf(d) + t * libm::sinf(d)
    };
    let top = r + rise;
    let at = |m: &mut Mesh, p: Vec3, n: Vec3| {
        m.verts.push(Vertex {
            pos: p.into(),
            normal: n.into(),
        });
        m.verts.len() as u32 - 1
    };
    let hub = at(m, centre * top, centre);
    let mut rows = Vec::new();
    for j in 1..=rings {
        let row: Vec<u32> = (0..spokes)
            .map(|i| {
                let b = i as f32 / spokes as f32 * TAU;
                let n = dir(b, reach(b) * j as f32 / rings as f32);
                at(m, n * top, n)
            })
            .collect();
        rows.push(row);
    }
    for i in 0..spokes {
        let i1 = (i + 1) % spokes;
        m.tri(hub, rows[0][i], rows[0][i1]);
        for j in 1..rings {
            let (a, b) = (&rows[j - 1], &rows[j]);
            m.tri(a[i], b[i], b[i1]);
            m.tri(a[i], b[i1], a[i1]);
        }
    }
    // The cliff: from the coast down under the sea's surface, facing outward.
    let coast: Vec<(u32, u32)> = (0..spokes)
        .map(|i| {
            let b = i as f32 / spokes as f32 * TAU;
            let n = dir(b, reach(b));
            let out = (n * n.dot(centre) - centre).normalize();
            (at(m, n * top, out), at(m, n * (r - 0.003), out))
        })
        .collect();
    for i in 0..spokes {
        let ((a, b), (c, d)) = (coast[i], coast[(i + 1) % spokes]);
        m.tri(a, b, d);
        m.tri(a, d, c);
    }
}

/// The long map table, with a chart spread on it, weights, dividers, rolled charts
/// and a lamp.
fn table(lib: &mut Library, f: &RoomFrame) {
    let (ta, to) = TABLE;
    let (hw, hd, h) = (2.3f32, 0.65f32, 0.92f32);
    guard(lib, f, (ta - hw, ta + hw), (to - hd, to + hd), h);
    slab(
        lib,
        f,
        (ta - hw, ta + hw),
        (to - hd, to + hd),
        (h - 0.06, h),
        kind::WOOD,
        WALNUT,
    );
    slab(
        lib,
        f,
        (ta - hw + 0.12, ta + hw - 0.12),
        (to - hd + 0.1, to + hd - 0.1),
        (h - 0.22, h - 0.06),
        kind::WOOD,
        DARK_WOOD,
    );
    let leg = [
        (0.0, 0.0),
        (0.05, 0.0),
        (0.05, 0.03),
        (0.036, 0.05),
        (0.03, 0.12),
        (0.056, 0.26),
        (0.05, 0.34),
        (0.032, 0.42),
        (0.03, 0.56),
        (0.046, 0.6),
        (0.058, 0.64),
        (0.058, h - 0.22),
        (0.0, h - 0.22),
    ];
    let leg = lib.shape(Mesh::lathe(&leg.map(Vec2::from), 24));
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            let (a, o) = (ta + x * (hw - 0.2), to + z * (hd - 0.15));
            lib.decor(leg.at(f.at(a, o, 0.0), Quat::IDENTITY, kind::WOOD, rgba(WALNUT, 1.0)));
        }
        let a = ta + x * (hw - 0.2);
        slab(
            lib,
            f,
            (a - 0.04, a + 0.04),
            (to - hd + 0.15, to + hd - 0.15),
            (0.14, 0.22),
            kind::WOOD,
            DARK_WOOD,
        );
    }
    slab(
        lib,
        f,
        (ta - hw + 0.2, ta + hw - 0.2),
        (to - 0.04, to + 0.04),
        (0.14, 0.2),
        kind::WOOD,
        DARK_WOOD,
    );
    // The chart, a little askew, with its coasts and a route.
    let chart = Spot {
        at: f.at(ta + 0.1, to, h),
        q: f.turn() * Quat::from_rotation_y(0.035),
    };
    let mut sheet = Inst::new(
        chart.at + Vec3::Y * 0.004,
        chart.q,
        Vec3::new(3.7, 0.008, 1.05),
        kind::PARCHMENT,
        [0.8, 0.7, 0.5, 1.0],
        0,
    );
    sheet.param = 1;
    lib.decor(sheet);
    let ink = rgba(SEPIA, 1.0);
    let coast = [
        (-1.75, 0.3),
        (-1.3, 0.12),
        (-0.9, 0.28),
        (-0.5, 0.05),
        (-0.1, 0.18),
        (0.3, -0.12),
        (0.7, 0.06),
        (1.1, -0.2),
        (1.5, -0.08),
        (1.78, -0.3),
    ];
    // Every other stroke a millimetre higher, as they overlap at their joints.
    for (k, w) in coast.windows(2).enumerate() {
        let y = 0.0095 + 0.001 * (k % 2) as f32;
        flat_stroke(lib, &chart, Vec2::from(w[0]), Vec2::from(w[1]), y, ink);
    }
    let isle = [(0.5, 0.3), (0.85, 0.36), (1.0, 0.22), (0.75, 0.15), (0.5, 0.3)];
    for (k, w) in isle.windows(2).enumerate() {
        let y = 0.0095 + 0.001 * (k % 2) as f32;
        flat_stroke(lib, &chart, Vec2::from(w[0]), Vec2::from(w[1]), y, ink);
    }
    for i in 0..7 {
        let p = Vec2::new(-1.4, -0.25).lerp(Vec2::new(0.6, 0.27), i as f32 / 7.0);
        let q = p + (Vec2::new(0.6, 0.27) - Vec2::new(-1.4, -0.25)) * 0.07;
        flat_stroke(lib, &chart, p, q, 0.0098, [0.55, 0.1, 0.06, 1.0]);
    }
    // Lead weights on its corners.
    let weight = [
        (0.0, 0.0),
        (0.045, 0.0),
        (0.045, 0.045),
        (0.035, 0.055),
        (0.012, 0.06),
        (0.012, 0.075),
        (0.0, 0.08),
    ];
    let weight = lib.shape(Mesh::lathe(&weight.map(Vec2::from), 16));
    for (x, z) in [(-1.8f32, -0.47f32), (1.8, -0.47), (-1.8, 0.47), (1.8, 0.47)] {
        lib.decor(weight.at(
            chart.at + chart.q * Vec3::new(x, 0.008, z),
            chart.q,
            kind::METAL,
            [0.35, 0.33, 0.3, 1.0],
        ));
    }
    // Dividers lying open on the chart.
    for e in [-1.0f32, 1.0] {
        chart.part(
            lib,
            Vec3::new(-0.6 + e * 0.05, 0.014, -0.2),
            Vec3::new(0.012, 0.01, 0.34),
            Quat::from_rotation_y(e * 0.16),
            kind::METAL,
            BRASS_RGBA,
        );
    }
    // Rolled charts at the far end.
    let roll = lib.shape(Mesh::cylinder(16));
    for i in 0..2 {
        let c = f.at(ta - hw + 0.45 + i as f32 * 0.11, to, h + 0.04);
        lib.decor(roll.sized(Vec3::new(0.08, 0.9, 0.08)).inst(
            c,
            f.turn() * Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_y(i as f32 * 2.0),
            kind::PARCHMENT,
            [0.74, 0.62, 0.42, 1.0],
        ));
    }
    // A brass oil lamp at the near end, its flame in a glass chimney.
    let lamp = Spot::new(f, ta + hw - 0.35, to - 0.2, 0.0);
    let base = lamp.at + Vec3::Y * h;
    let font = [
        (0.0, 0.0),
        (0.08, 0.0),
        (0.08, 0.012),
        (0.05, 0.03),
        (0.035, 0.07),
        (0.06, 0.1),
        (0.065, 0.13),
        (0.05, 0.155),
        (0.038, 0.16),
        (0.038, 0.175),
        (0.0, 0.175),
    ];
    let font = lib.shape(Mesh::lathe(&font.map(Vec2::from), 32));
    lib.decor(font.at(base, Quat::IDENTITY, kind::METAL, BRASS_RGBA));
    let chimney = [(0.03, 0.0), (0.05, 0.04), (0.048, 0.09), (0.026, 0.15), (0.025, 0.22)];
    let chimney = lib.shape(Mesh::lathe(&chimney.map(Vec2::from), 32));
    lib.translucent(chimney.at(
        base + Vec3::Y * 0.172,
        Quat::IDENTITY,
        kind::CLEAR,
        [0.95, 0.92, 0.85, 0.08],
    ));
    lib.translucent(flame(base + Vec3::Y * 0.18, (0.026, 0.06), [1.0, 0.62, 0.25, 4.0]));
    lib.light(
        lamp.at + Vec3::Y * (h + 0.45),
        5.5,
        [1.0, 0.62, 0.3],
        0.8,
        LightKind::Flicker,
    );
}

/// An inked line on the table's chart, from `p` to `q` (across, toward the door).
fn flat_stroke(lib: &mut Library, chart: &Spot, p: Vec2, q: Vec2, y: f32, ink: [f32; 4]) {
    let d = q - p;
    let m = (p + q) * 0.5;
    chart.part(
        lib,
        Vec3::new(m.x, y, m.y),
        Vec3::new(d.length() + 0.012, 0.003, 0.014),
        Quat::from_rotation_y(-libm::atan2f(d.y, d.x)),
        kind::PLAIN,
        ink,
    );
}

/// A model ship sailing the air over the map table, heeled a little in a wind no one
/// else feels, rising and falling and rocking as if on a slow swell, its pennant
/// streaming: a round hull, two masts with their yards and bellied sails, a bowsprit
/// and stays, and a lantern at the stern. Once the room is finished it sets out round
/// the globe (`voyage`).
fn ship(lib: &mut Library, f: &RoomFrame) {
    let s = Spot {
        at: f.at(TABLE.0 + 0.7, TABLE.1 - 0.1, 2.55),
        q: f.turn() * Quat::from_rotation_y(0.5) * Quat::from_rotation_x(0.1),
    };
    // In the ship's frame: x toward the bow, y up, z abeam.
    let p = |v: Vec3| s.at + s.q * v;
    let hull_rgba = rgba([0.22, 0.11, 0.05], 1.0);
    let canvas = [0.88, 0.84, 0.74, 1.0];
    let rope = [0.2, 0.15, 0.09, 1.0];
    let swell = Motion::Bob {
        amp: 0.05,
        period: 8.0,
        rock: 0.06,
    };
    let voyage = voyage(lib, f, s.at, s.q * Vec3::X);
    let m = lib.mover(s.at, swell, 0.0, Some(voyage));
    // Touched, or struck by a thrown book, it rolls on its swell and rights itself,
    // its timbers creaking (and goes on doing so as it sails round the globe).
    let hit = Touchable::new(
        "A model ship",
        p(Vec3::new(0.18, 0.37, 0.0)),
        Vec3::new(1.3, 0.95, 0.46),
    );
    let rocked = lib.touchable(hit.turned(s.q).struck().riding(m));
    let roll = Kick::Ring {
        axis: s.q * Vec3::X,
        amp: 0.2,
        period: 2.4,
        secs: 6.0,
    };
    lib.reacting(m, Reacts::new(rocked, roll));
    lib.cue(Cue::new(When::Touched(rocked), Sfx::Creak, s.at, 0.35));
    let (stern, bow) = (-0.42f32, 0.44f32);
    let deck = |x: f32| {
        let t = (x - stern) / (bow - stern) * 2.0 - 1.0;
        0.07 + 0.05 * t * t
    };
    let body = hull(lib, stern, bow, deck);
    lib.moving(m, body.at(s.at, s.q, kind::WOOD, hull_rgba));
    lib.moving(
        m,
        Inst::new(
            p(Vec3::new(-0.32, deck(-0.32) + 0.04, 0.0)),
            s.q,
            Vec3::new(0.18, 0.08, 0.19),
            kind::WOOD,
            hull_rgba,
            0,
        ),
    );
    let spar = lib.shape(Mesh::cylinder(10));
    let spar_between = |a: Vec3, b: Vec3, d: f32, color: [f32; 4]| {
        let v = b - a;
        spar.sized(Vec3::new(d, v.length(), d)).inst(
            p((a + b) * 0.5),
            s.q * Quat::from_rotation_arc(Vec3::Y, v.normalize()),
            kind::WOOD,
            color,
        )
    };
    let bowsprit = Vec3::new(0.8, 0.24, 0.0);
    lib.moving(
        m,
        spar_between(Vec3::new(0.36, deck(0.36), 0.0), bowsprit, 0.018, hull_rgba),
    );
    let mut tops = Vec::new();
    for (x, tall) in [(0.18f32, 0.75f32), (-0.15, 0.62)] {
        let foot = Vec3::new(x, deck(x), 0.0);
        let top = foot + Vec3::Y * tall;
        tops.push(top);
        lib.moving(m, spar_between(foot - Vec3::Y * 0.02, top, 0.022, hull_rgba));
        for (y, w) in [(0.32f32, 0.36f32), (0.58, 0.28)] {
            if y > tall {
                continue;
            }
            let yard = foot + Vec3::Y * (0.1 + y * tall / 0.75);
            // Braced round a little, as the sails are.
            let brace = Quat::from_rotation_y(0.25);
            let half = brace * Vec3::new(0.0, 0.0, w * 0.5 + 0.02);
            lib.moving(m, spar_between(yard - half, yard + half, 0.012, hull_rgba));
            let sail = lib.shape(bellied(w, 0.2));
            lib.moving(
                m,
                sail.at(
                    p(yard + Vec3::new(0.012, -0.1, 0.0)),
                    s.q * brace * Quat::from_mat3(&Mat3::from_cols(Vec3::Z, Vec3::X, Vec3::Y)),
                    kind::CLOTH,
                    canvas,
                ),
            );
        }
    }
    // Stays from the mastheads to the bowsprit and the stern.
    for (a, b) in [
        (tops[0], bowsprit),
        (tops[1], tops[0] - Vec3::Y * 0.2),
        (tops[1], Vec3::new(stern + 0.02, deck(stern) + 0.02, 0.0)),
    ] {
        lib.moving(m, spar_between(a, b, 0.006, rope));
    }
    let lantern = lib.shape(Mesh::sphere(12));
    lib.moving(
        m,
        lantern.sized(Vec3::new(0.04, 0.05, 0.04)).inst(
            p(Vec3::new(stern - 0.01, deck(stern) + 0.07, 0.0)),
            s.q,
            kind::EMISSIVE,
            [1.0, 0.65, 0.3, 6.0],
        ),
    );
    // The pennant at the foremast's head, streaming forward and stirring.
    let head = tops[0];
    let stream = Motion::Swing {
        axis: s.q * Vec3::Y,
        amp: 0.2,
        period: 4.5,
    };
    let pennant = lib.mover(p(head), stream, 1.3, Some(m));
    let flick = Kick::Ring {
        axis: s.q * Vec3::Y,
        amp: 0.45,
        period: 0.9,
        secs: 3.0,
    };
    lib.reacting(pennant, Reacts::new(rocked, flick).after(0.2));
    lib.moving(
        pennant,
        Inst::new(
            p(head + Vec3::new(0.08, -0.02, 0.0)),
            s.q,
            Vec3::new(0.15, 0.035, 0.006),
            kind::CLOTH,
            [0.6, 0.08, 0.06, 1.0],
            0,
        ),
    );
}

/// The ship's voyage once the room is finished: it comes about, sails off the map
/// table to the globe, rising a little, and from then on sails round it, once a
/// minute, well over everyone's heads. `at` is where it rests and `heading` its bow;
/// returns the mover the ship rides.
fn voyage(lib: &mut Library, f: &RoomFrame, at: Vec3, heading: Vec3) -> u32 {
    let fin = Finish::Room(f.dept);
    let (r, rise) = (1.75f32, 0.3f32);
    let round = f.at(GLOBE.0, GLOBE.1, 0.0).with_y(at.y + rise);
    // Its course runs past the globe `r` off, on whichever side is nearer its bow,
    // and meets the circle it will sail where it touches it.
    let to_globe = (round - at).with_y(0.0);
    let d = to_globe.length();
    let bow = heading.with_y(0.0).normalize();
    let off = libm::asinf(r / d);
    let course = [off, -off]
        .map(|a| Quat::from_rotation_y(a) * (to_globe / d))
        .into_iter()
        .max_by(|p, q| p.dot(bow).total_cmp(&q.dot(bow)))
        .expect("two ways round");
    let meets = at + course * (d * d - r * r).sqrt() + Vec3::Y * rise;
    let way = Vec3::Y.cross(meets - round).dot(course).signum();
    let circling = Motion::Spin {
        axis: Vec3::Y,
        rate: way * TAU / 60.0,
    };
    let circles = lib.mover(round, circling, 0.0, None);
    // Only its turning waits, still until the ship has nearly come to the circle.
    lib.awaiting(circles, Awaits::starts(fin).after(16.0).over(8.0));
    let shift = |by: Vec3, turn: Quat| Change::Shifts { by, turn, scale: 1.0 };
    let sails = lib.mover(at, Motion::Still, 0.0, Some(circles));
    lib.awaiting(
        sails,
        Awaits::new(fin, shift(meets - at, Quat::IDENTITY))
            .after(6.0)
            .over(12.0),
    );
    let comes_about = lib.mover(at, Motion::Still, 0.0, Some(sails));
    let about = shift(Vec3::ZERO, Quat::from_rotation_arc(bow, course));
    lib.awaiting(comes_about, Awaits::new(fin, about).after(2.0).over(4.0));
    // The wind filling its sails as it sets off.
    lib.cue(Cue::new(fin, Sfx::Whoosh, at, 0.6).after(6.0));
    comes_about
}

/// The ship's hull from `stern` to `bow` along x, its deck at `deck(x)`: a round
/// bottom swept along the deck, full aft and fining to a stem at the bow (the swept
/// section keeps its deck on the path, so the bottom rises as it narrows).
fn hull(lib: &mut Library, stern: f32, bow: f32, deck: impl Fn(f32) -> f32) -> Shape {
    let n = 16;
    let xs: Vec<f32> = (0..n)
        .map(|k| stern + (bow - stern) * k as f32 / (n - 1) as f32)
        .collect();
    // The first step level, so the section starts (and stays) upright.
    let path: Vec<Vec3> = (xs.iter().enumerate())
        .map(|(k, &x)| Vec3::new(x, deck(xs[k.max(1)]), 0.0))
        .collect();
    let scale: Vec<f32> = (xs.iter())
        .map(|&x| {
            let t = (x - stern) / (bow - stern);
            if t < 0.4 {
                0.85 + 0.15 * t / 0.4
            } else {
                1.0 - 0.9 * libm::powf((t - 0.4) / 0.6, 1.6)
            }
        })
        .collect();
    // Across the sweep: x is up, y abeam. The deck closes the half-round section.
    let section: Vec<Vec2> = (0..=12)
        .map(|k| {
            let a = k as f32 / 12.0 * PI;
            Vec2::new(-0.15 * libm::sinf(a), 0.12 * libm::cosf(a))
        })
        .collect();
    lib.shape(Mesh::sweep(&path, &scale, &section, true))
}

/// A sail `w` wide and `h` tall bellied out by the wind: a crescent across it (x),
/// bulging toward +y, made `h` deep along z.
fn bellied(w: f32, h: f32) -> Mesh {
    let (belly, t) = (0.11 * w, 0.006);
    let n = 10;
    let bulge = |k: usize| {
        let x = -w * 0.5 + w * k as f32 / n as f32;
        Vec2::new(x, belly * (1.0 - (2.0 * x / w).powi(2)))
    };
    let mut outline: Vec<Vec2> = (0..=n).map(bulge).collect();
    outline.extend((0..=n).rev().map(|k| bulge(k) - Vec2::Y * t));
    Mesh::prism(&outline, h)
}
