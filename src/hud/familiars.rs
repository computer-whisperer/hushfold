//! The familiars in the HUD: their birds in the armful's panel (bright riding, dim
//! posted), the chooser G held opens by the crosshair, and what a familiar does where
//! it is posted (`Game::reach`) put into words, with a courier's goals marked.

use super::*;
use crate::game::{Reach, Role};

/// A familiar's bird, `s` pixels across at `c`: a crane side on (wings raised, neck
/// and tail up), or a swift from above (sickle wings swept back, a forked tail);
/// filled, or else (`solid` false) outlined.
pub(super) fn bird(painter: &egui::Painter, c: Pos2, s: f32, role: Role, col: Color32, solid: bool) {
    let p = |x: f32, y: f32| c + Vec2::new(x, y) * s;
    let parts: Vec<Vec<Pos2>> = match role {
        Role::Shelver => vec![
            // The wings raised over the body as one, the body, the neck with the head
            // bent down at its tip, and the tail.
            vec![p(-0.14, 0.1), p(0.04, -0.5), p(0.16, 0.1)],
            vec![p(-0.24, 0.14), p(0.0, 0.04), p(0.24, 0.14), p(0.0, 0.28)],
            vec![p(-0.2, 0.16), p(-0.5, -0.12), p(-0.12, 0.12)],
            vec![p(-0.5, -0.12), p(-0.58, -0.02), p(-0.45, -0.07)],
            vec![p(0.12, 0.12), p(0.52, -0.14), p(0.2, 0.17)],
        ],
        Role::Courier => vec![
            // The wings, the body from a pointed head, the two prongs of the tail.
            vec![p(-0.02, -0.12), p(-0.52, 0.22), p(-0.08, 0.06)],
            vec![p(0.02, -0.12), p(0.52, 0.22), p(0.08, 0.06)],
            vec![p(0.0, -0.36), p(0.08, -0.04), p(0.0, 0.24), p(-0.08, -0.04)],
            vec![p(-0.03, 0.18), p(-0.13, 0.42), p(0.0, 0.26)],
            vec![p(0.03, 0.18), p(0.13, 0.42), p(0.0, 0.26)],
        ],
    };
    let (fill, line) = if solid {
        (col, Stroke::NONE)
    } else {
        (Color32::TRANSPARENT, Stroke::new(1.0_f32, col))
    };
    for part in parts {
        painter.add(egui::Shape::convex_polygon(part, fill, line));
    }
}

fn colour(role: Role) -> Color32 {
    bright(role.light())
}

/// The familiars' row in the armful's panel: a bird for each, riding first and bright,
/// posted dim and outlined; and how to post one.
pub(super) fn row(ui: &mut egui::Ui, g: &Game, p: Prompts) {
    let mut birds: Vec<(Role, bool)> = g.familiars().collect();
    if birds.is_empty() {
        return;
    }
    birds.sort_by_key(|&(role, posted)| (role as usize, posted));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        for &(role, posted) in &birds {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
            let col = if posted {
                colour(role).gamma_multiply(0.5)
            } else {
                colour(role)
            };
            bird(ui.painter(), rect.center(), 18.0, role, col, !posted);
        }
        let text = if birds.iter().any(|&(_, posted)| !posted) {
            format!("  {} post · hold to choose", p.name(Act::Post))
        } else {
            "  all posted".to_string()
        };
        ui.label(RichText::new(text).font(serif(12.0)).color(DIM));
    });
}

/// "4 books" or "1 book".
fn books(n: usize) -> String {
    if n == 1 { "1 book".into() } else { format!("{n} books") }
}

/// What a familiar does where `r` has it posted, in a line: how many of the books
/// lying in its reach it takes, and for a courier, where to.
fn summary(r: &Reach) -> String {
    if r.lying == 0 {
        return format!("No loose books within {:.0} m", r.radius);
    }
    let of = format!("{} of the {} within {:.0} m", r.takes.len(), books(r.lying), r.radius);
    match r.role {
        Role::Shelver => format!("Files {of} · {} case sides in its walk", r.faces.len()),
        Role::Courier if r.takes.is_empty() => format!("Carries {of}"),
        Role::Courier => {
            let mut goals: Vec<&(glam::Vec3, usize, String)> = r.goals.iter().collect();
            goals.sort_by_key(|g| std::cmp::Reverse(g.1));
            let mut to: Vec<String> = goals.iter().take(3).map(|g| format!("{} to {}", g.1, g.2)).collect();
            if goals.len() > 3 {
                to.push("…".into());
            }
            format!("Carries {of}: {}", to.join(", "))
        }
    }
}

/// The tip over a posted familiar aimed at: what it is, what it is doing, and how to
/// take it back; under that, what it takes where it is posted.
pub(super) fn tip(g: &Game, i: usize, p: Prompts) -> String {
    let Some((role, _)) = g.familiars().nth(i) else {
        return String::new();
    };
    let mut t = format!(
        "{} · {} · {} take it back",
        title(role),
        g.familiar_doing(i),
        p.name(Act::Post)
    );
    if let Some(r) = g.reach.as_ref().filter(|r| r.of == Some(i)) {
        t.push('\n');
        t.push_str(&summary(r));
    }
    t
}

fn title(role: Role) -> &'static str {
    match role {
        Role::Shelver => "Shelver",
        Role::Courier => "Courier",
    }
}

/// G held: a crane and a swift either side of the crosshair, how many of each ride,
/// the one chosen bright and ringed; what it would do at the floor aimed at below.
pub(super) fn chooser(painter: &egui::Painter, g: &Game, c: Pos2, choice: Role) {
    for (role, side) in [(Role::Shelver, -1.0), (Role::Courier, 1.0)] {
        let riding = g.familiars().filter(|&(r, posted)| r == role && !posted).count();
        let at = c + Vec2::new(side * 86.0, -4.0);
        let chosen = role == choice;
        let col = match (chosen, riding) {
            (_, 0) => DIM.gamma_multiply(0.4),
            (true, _) => colour(role),
            (false, _) => colour(role).gamma_multiply(0.45),
        };
        painter.circle_filled(
            at,
            30.0,
            Color32::from_rgba_unmultiplied(10, 8, 6, if chosen { 170 } else { 110 }),
        );
        if chosen {
            painter.circle_stroke(at, 30.0, Stroke::new(1.5_f32, col));
        }
        bird(painter, at, 40.0, role, col, riding > 0);
        painter.text(
            at + Vec2::new(0.0, 34.0),
            Align2::CENTER_TOP,
            title(role),
            serif(14.0),
            col,
        );
        let count = if riding == 0 {
            "none riding".to_string()
        } else {
            format!("{riding} riding")
        };
        painter.text(at + Vec2::new(0.0, 52.0), Align2::CENTER_TOP, count, serif(12.0), DIM);
    }
    let line = match &g.reach {
        Some(r) => (summary(r), INK),
        None if g.reach_pending() => ("…".to_string(), DIM),
        None => (g.post_refused().unwrap_or("Aim at open floor nearby.").to_string(), DIM),
    };
    let galley = painter.layout_no_wrap(line.0, serif(15.0), line.1);
    let r = Rect::from_center_size(c + Vec2::new(0.0, 96.0), galley.size() + Vec2::new(14.0, 6.0));
    painter.rect_filled(r, 4.0, Color32::from_rgba_unmultiplied(10, 8, 6, 150));
    painter.galley(r.min + Vec2::new(7.0, 3.0), galley, line.1);
    painter.text(
        c + Vec2::new(0.0, 122.0),
        Align2::CENTER_TOP,
        "move to choose · release to post",
        serif(12.0),
        DIM,
    );
}

/// A courier's goals in `reach`, each marked where it is with how many it would take
/// there.
pub(super) fn goals(painter: &egui::Painter, g: &Game, vp: &Mat4, screen: Vec2) {
    let Some(r) = g.reach.as_ref().filter(|r| r.role == Role::Courier) else {
        return;
    };
    let col = colour(Role::Courier);
    for (goal, n, name) in &r.goals {
        let Some(q) = project(vp, *goal + Vec3::Y * 1.4, screen) else {
            continue;
        };
        let d = 6.0;
        let pts = vec![
            q + Vec2::new(0.0, -d),
            q + Vec2::new(d, 0.0),
            q + Vec2::new(0.0, d),
            q + Vec2::new(-d, 0.0),
        ];
        painter.add(egui::Shape::convex_polygon(
            pts,
            col,
            Stroke::new(1.0_f32, Color32::from_black_alpha(170)),
        ));
        painter.text(
            q + Vec2::new(0.0, 9.0),
            Align2::CENTER_TOP,
            format!("{name} · {}", books(*n)),
            serif(13.0),
            col,
        );
    }
}
