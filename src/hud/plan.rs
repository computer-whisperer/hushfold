//! The plan of the library, opened at a plan board (`Does::Plan`): each storey's
//! rooms where they stand, how much of each is home, which are veiled, and where you
//! are.

use super::*;

/// The plan's window; closing it goes back to the stacks.
pub(super) fn plan(ctx: &egui::Context, g: &Game, p: Prompts, actions: &mut Vec<HudAction>) {
    let screen = ctx.content_rect().size();
    let storeys = g.lib.storeys();
    let here = g.lib.world.level_at(g.player.pos);
    let mut open = true;
    egui::Window::new(RichText::new("The plan of the library").font(serif(24.0)).color(GOLD))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(panel_frame().fill(Color32::from_rgba_unmultiplied(24, 16, 12, 240)))
        .open(&mut open)
        .show(ctx, |ui| {
            // Each storey's plan side by side, as large as fits.
            let wide = ((screen.x * 0.85 - 24.0 * storeys as f32) / storeys as f32).min(if storeys == 1 {
                760.0
            } else {
                340.0
            });
            ui.horizontal_top(|ui| {
                for l in 0..storeys {
                    let Some((lo, hi)) = bounds(g, l) else { continue };
                    let span = hi - lo;
                    let tall = (wide * span.y / span.x).min(screen.y * 0.6);
                    ui.vertical(|ui| {
                        let name = storey_name(g, l);
                        let col = if l == here { GOLD } else { INK };
                        ui.label(RichText::new(name).font(serif(17.0)).color(col));
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, tall), egui::Sense::hover());
                        storey(ui.painter(), rect, g, l, (lo, hi), l == here);
                    });
                    ui.add_space(12.0);
                }
            });
            ui.add_space(6.0);
            let (home, all) = (g.dept_shelved.iter().sum::<u32>(), g.dept_total.iter().sum::<u32>());
            ui.label(
                RichText::new(format!("{home} of {all} books home."))
                    .font(serif(15.0))
                    .color(INK),
            );
            ui.label(
                RichText::new(format!("Press {} to return to the stacks.", p.name(Act::Pause)))
                    .font(serif(13.0))
                    .color(DIM),
            );
        });
    if !open {
        actions.push(HudAction::Show(Screen::Play));
    }
}

/// What a storey is called on the plan.
fn storey_name(g: &Game, l: usize) -> &'static str {
    match (g.layout, l) {
        (Layout::Hall, _) => "The Hall",
        (_, 0) => "Ground floor",
        (_, 1) => "First floor",
        _ => "Top floor",
    }
}

/// The rooms on storey `l`, all of them (x, z): what its plan shows.
fn bounds(g: &Game, l: usize) -> Option<(Vec2, Vec2)> {
    let rooms = g.lib.rooms.iter().filter(|r| r.level == l);
    rooms.fold(None, |b, r| {
        let (mn, mx) = (glam_xy(r.min), glam_xy(r.max));
        Some(b.map_or((mn, mx), |(lo, hi): (Vec2, Vec2)| (lo.min(mn), hi.max(mx))))
    })
}

fn glam_xy(v: glam::Vec2) -> Vec2 {
    Vec2::new(v.x, v.y)
}

/// Department `d`'s room as the plan draws it. The Hall's wings are its two ends,
/// but the West Wing's room runs on through the reading room to the veil, so there
/// a wing is drawn only as far as its cases stand (and a little more).
fn shown(g: &Game, d: usize, (mn, mx): (Vec2, Vec2)) -> (Vec2, Vec2) {
    if g.layout != Layout::Hall {
        return (mn, mx);
    }
    let reach = crate::library::UNIT_W * 0.5 + 1.5;
    let cases =
        (g.lib.faces.iter())
            .filter(|f| g.lib.dept_of(f.category) == d)
            .fold(None, |b: Option<(Vec2, Vec2)>, f| {
                let c = Vec2::new(f.center.x, f.center.z);
                let (lo, hi) = (c - Vec2::splat(reach), c + Vec2::splat(reach));
                Some(b.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))))
            });
    match cases {
        Some((lo, hi)) => (mn.max(lo), mx.min(hi)),
        None => (mn, mx),
    }
}

/// Storey `l`'s plan in `rect`, north up: its rooms, the middle they stand round, and
/// you, if you are on it.
fn storey(painter: &egui::Painter, rect: Rect, g: &Game, l: usize, (lo, hi): (Vec2, Vec2), here: bool) {
    let pad = 6.0;
    let span = hi - lo;
    let s = ((rect.width() - 2.0 * pad) / span.x).min((rect.height() - 2.0 * pad) / span.y);
    let mid = (lo + hi) * 0.5;
    let at = |x: f32, z: f32| rect.center() + Vec2::new(x - mid.x, z - mid.y) * s;
    painter.rect_filled(rect, 4.0, Color32::from_rgba_unmultiplied(40, 30, 22, 200));
    // The middle: the atrium the rooms stand round, or the Hall's reading room.
    let middle = if g.layout == Layout::Hall {
        "Reading room"
    } else {
        "Atrium"
    };
    painter.text(at(mid.x, mid.y), Align2::CENTER_CENTER, middle, serif(12.0), DIM);
    for (d, room) in g.lib.rooms.iter().enumerate().filter(|(_, r)| r.level == l) {
        let (mn, mx) = shown(g, d, (glam_xy(room.min), glam_xy(room.max)));
        let r = Rect::from_two_pos(at(mn.x, mn.y), at(mx.x, mx.y));
        let first = g.lib.catalog.departments[d].categories.start;
        let colour = catalog::category_color(&g.lib.catalog.categories[first]);
        let tint = |k: f32, a: u8| {
            let c = |v: f32| (v * k * 255.0).clamp(0.0, 255.0) as u8;
            Color32::from_rgba_unmultiplied(c(colour[0]), c(colour[1]), c(colour[2]), a)
        };
        let (home, all) = (g.dept_shelved[d], g.dept_total[d].max(1));
        let done = home >= all;
        let open = g.dept_open(d);
        if open {
            painter.rect_filled(r, 2.0, tint(0.22, 255));
            // Filled from the floor of the room up as its books come home.
            let k = home as f32 / all as f32;
            let full = Rect::from_min_max(Pos2::new(r.min.x, r.max.y - r.height() * k), r.max);
            painter.rect_filled(full, 2.0, tint(0.5, 220));
        } else {
            painter.rect_filled(r, 2.0, Color32::from_rgb(22, 18, 15));
        }
        let edge = if done {
            Stroke::new(2.0_f32, GOLD)
        } else {
            Stroke::new(1.0_f32, DIM)
        };
        painter.rect_stroke(r, 2.0, edge, egui::StrokeKind::Inside);
        let name = &g.lib.catalog.departments[d].name;
        let state = if done {
            "in order".to_string()
        } else if open {
            format!("{}%", (home as f32 * 100.0 / all as f32).floor())
        } else {
            "veiled".to_string()
        };
        let size = (r.width() / 9.0).clamp(10.0, 14.0);
        let col = if open { INK } else { DIM };
        painter.text(
            r.center() - Vec2::new(0.0, size * 0.6),
            Align2::CENTER_CENTER,
            name,
            serif(size),
            col,
        );
        let state_col = if done { GOLD } else { col };
        painter.text(
            r.center() + Vec2::new(0.0, size * 0.7),
            Align2::CENTER_CENTER,
            state,
            serif(size - 1.0),
            state_col,
        );
    }
    if here {
        let p = g.player.pos;
        let c = at(p.x, p.z);
        let ahead = Vec2::new(libm::sinf(g.player.yaw), -libm::cosf(g.player.yaw));
        let side = Vec2::new(-ahead.y, ahead.x);
        let tip = c + ahead * 9.0;
        painter.add(egui::Shape::convex_polygon(
            vec![tip, c - ahead * 4.0 + side * 5.0, c - ahead * 4.0 - side * 5.0],
            GOLD,
            Stroke::new(1.0_f32, Color32::BLACK),
        ));
        painter.text(c + Vec2::new(0.0, 14.0), Align2::CENTER_TOP, "you", serif(11.0), GOLD);
    }
}
