//! DREAMZ Diamond Dream AFK screen effect (.25, Kela's pick over the
//! old GTA-feel idle): while away on the AFK idle timer the screen
//! softly darkens at the edges, diamonds and sparkles drift down
//! (the login screen's own painter, capped ~20 fps), and a small
//! "DREAMZ \u{2022} Away" glow sits at the bottom, over the slow
//! movie orbit in `Camera::idle_cinematic`. Any input clears
//! `auto_away` in the frame loop, so this snaps back clear at once.
//! Reduce animations freezes the diamonds at a still frame and
//! stops the orbit. Never logs anyone off; focus loss alone never
//! starts it (only the inactivity timer does).

use super::App;
use egui::{Color32, FontId, Stroke};

impl App {
    pub(super) fn diamond_dream_overlay(&self, ctx: &egui::Context) {
        let Some(since) = self.diamond_dream_since else {
            return;
        };
        if !self.in_world() {
            return;
        }
        // Gentle 1.2 s fade-in; snap-back on input is instant
        // because `diamond_dream_since` clears with `auto_away`.
        let strength = (since.elapsed().as_secs_f32() / 1.2).clamp(0.0, 1.0);
        let rect = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("dreamz_diamond_dream_afk"),
        ));

        // Soft vignette: navy bands deepening toward each edge,
        // centre left clear so the avatar stays the picture.
        let bands = 18;
        let depth = (rect.width().min(rect.height()) * 0.22).max(24.0);
        for i in 0..bands {
            let f = i as f32 / bands as f32; // 0 at edge, 1 inward
            let alpha = (120.0 * (1.0 - f) * (1.0 - f) * strength) as u8;
            if alpha == 0 {
                continue;
            }
            let color = Color32::from_rgba_unmultiplied(4, 10, 28, alpha); // theme-guard: content — Diamond Dream vignette
            let inset = depth * f;
            let band = depth / bands as f32 + 1.0;
            let r = rect.shrink(inset);
            // top / bottom / left / right strips of this ring
            painter.rect_filled(
                egui::Rect::from_min_max(r.min, egui::pos2(r.max.x, r.min.y + band)),
                0.0,
                color,
            );
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(r.min.x, r.max.y - band), r.max),
                0.0,
                color,
            );
            painter.rect_filled(
                egui::Rect::from_min_max(r.min, egui::pos2(r.min.x + band, r.max.y)),
                0.0,
                color,
            );
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(r.max.x - band, r.min.y), r.max),
                0.0,
                color,
            );
        }

        // Falling diamonds + sparkles: the login painter, frozen
        // still under Reduce animations.
        let t = crate::ui::login::dreamz_time(ctx, !self.settings.reduce_motion);
        crate::ui::login::dreamz_sparkles(&painter, rect, t, 36, strength);
        crate::ui::login::dreamz_animated_overlay(&painter, rect, t, strength);

        // "DREAMZ \u{2022} Away" glow pill, bottom centre.
        let label = aurora_i18n::tr!("dreamz-away-glow");
        let font = FontId::proportional(15.0);
        let galley = painter.layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE); // theme-guard: content — Diamond Dream AFK glow
        let pad = egui::vec2(18.0, 8.0);
        let size = galley.size() + pad * 2.0;
        let pill = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.bottom() - 44.0),
            size,
        );
        let a = strength;
        painter.rect_filled(
            pill.expand(6.0),
            18.0,
            Color32::from_rgba_unmultiplied(0, 145, 255, (36.0 * a) as u8), // theme-guard: content — Diamond Dream glow
        );
        painter.rect_filled(
            pill,
            14.0,
            Color32::from_rgba_unmultiplied(4, 14, 36, (170.0 * a) as u8), // theme-guard: content — Diamond Dream glow
        );
        painter.rect_stroke(
            pill,
            14.0,
            Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(77, 184, 255, (200.0 * a) as u8), // theme-guard: content — Diamond Dream glow
            ),
            egui::StrokeKind::Inside,
        );
        painter.galley(
            pill.min + pad,
            galley,
            Color32::from_rgba_unmultiplied(191, 230, 255, (255.0 * a) as u8), // theme-guard: content — Diamond Dream glow
        );
    }
}
