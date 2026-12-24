//! DREAMZ Away screen themes (.29, balanced .33): the animated
//! effect behind the "DREAMZ • Away" glow, chosen in
//! Preferences › Chat › Away and replies. One painter serves
//! the full-screen overlay and the picker's preview thumbnails,
//! so what she picks is what she gets. The picker groups them
//! Female / Male / Everybody, so the choice is not only girly;
//! every theme keeps the centre clear, drifts gently, and snaps
//! back on input (the overlay clears with `auto_away`).

use egui::{Color32, Pos2, Rect, Stroke};

/// One Away theme: id kept in the settings, label key, colours,
/// and the motif it drifts.
pub struct AwayTheme {
    pub id: &'static str,
    pub label: &'static str,
    /// Which picker group it sits under. Anyone may pick any
    /// theme; the group only keeps the choice balanced.
    pub group: Group,
    pub deep: Color32,
    pub accent: Color32,
    pub accent2: Color32,
    pub motif: Motif,
}

/// The picker's three groups, in the order it shows them.
#[derive(Clone, Copy, PartialEq)]
pub enum Group {
    Female,
    Male,
    Everybody,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Motif {
    Diamonds,
    Roses,
    Butterflies,
    Velvet,
    Crown,
    Street,
    Neon,
    Smoke,
    Carbon,
    /// .33: crowns alternating with diamonds (king / queen).
    CrownDiamond,
    /// .33: rising steel-blue smoke under three claw slashes.
    SteelDragon,
    /// .33: silver-blue stars and sparkles.
    Stars,
    /// .33: slow ocean waves.
    Waves,
    /// .33: blue roses alternating with diamonds.
    RoseDiamond,
    /// .33: crescent moons alternating with roses.
    MoonRose,
}

const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// Every Away theme. Diamond Dream stays first: it is the
/// default and the fallback for an unknown saved id. The
/// picker reorders by `group` (Female, Male, Everybody).
pub const THEMES: &[AwayTheme] = &[
    AwayTheme {
        id: "diamond",
        label: "ui-options-away-theme-diamond",
        group: Group::Female,
        deep: c(4, 10, 28),
        accent: c(0, 145, 255),
        accent2: c(191, 230, 255),
        motif: Motif::Diamonds,
    },
    AwayTheme {
        id: "roses",
        label: "ui-options-away-theme-roses",
        group: Group::Female,
        deep: c(6, 12, 44),
        accent: c(38, 132, 255),
        accent2: c(150, 200, 255),
        motif: Motif::Roses,
    },
    AwayTheme {
        id: "butterfly",
        label: "ui-options-away-theme-butterfly",
        group: Group::Female,
        deep: c(10, 8, 40),
        accent: c(120, 90, 255),
        accent2: c(120, 220, 255),
        motif: Motif::Butterflies,
    },
    AwayTheme {
        id: "purple",
        label: "ui-options-away-theme-purple",
        group: Group::Female,
        deep: c(24, 6, 44),
        accent: c(168, 85, 247),
        accent2: c(240, 200, 255),
        motif: Motif::Velvet,
    },
    AwayTheme {
        id: "midnight-king",
        label: "ui-options-away-theme-midnight-king",
        group: Group::Male,
        deep: c(8, 8, 10),
        accent: c(212, 175, 55),
        accent2: c(255, 230, 160),
        motif: Motif::Crown,
    },
    AwayTheme {
        id: "street-royalty",
        label: "ui-options-away-theme-street-royalty",
        group: Group::Male,
        deep: c(10, 10, 16),
        accent: c(255, 190, 40),
        accent2: c(255, 255, 255),
        motif: Motif::Street,
    },
    AwayTheme {
        id: "neon-city",
        label: "ui-options-away-theme-neon-city",
        group: Group::Everybody,
        deep: c(4, 8, 24),
        accent: c(0, 230, 255),
        accent2: c(255, 60, 200),
        motif: Motif::Neon,
    },
    AwayTheme {
        id: "dragon-smoke",
        label: "ui-options-away-theme-dragon-smoke",
        group: Group::Male,
        deep: c(10, 12, 12),
        accent: c(80, 220, 170),
        accent2: c(200, 255, 230),
        motif: Motif::Smoke,
    },
    AwayTheme {
        id: "carbon-diamond",
        label: "ui-options-away-theme-carbon-diamond",
        group: Group::Everybody,
        deep: c(12, 12, 16),
        accent: c(160, 200, 255),
        accent2: c(255, 255, 255),
        motif: Motif::Carbon,
    },
    // .33 additions: two female, two male, three everybody,
    // so with the themes above the picker holds six female,
    // five male and five everybody designs. Black, electric
    // blue and silver/diamond throughout, as DREAMZ wears.
    AwayTheme {
        id: "diamond-queen",
        label: "ui-options-away-theme-diamond-queen",
        group: Group::Female,
        deep: c(14, 6, 34),
        accent: c(150, 110, 255),
        accent2: c(220, 235, 255),
        motif: Motif::CrownDiamond,
    },
    AwayTheme {
        id: "moonlight-roses",
        label: "ui-options-away-theme-moonlight-roses",
        group: Group::Female,
        deep: c(6, 10, 38),
        accent: c(90, 170, 255),
        accent2: c(235, 242, 255),
        motif: Motif::MoonRose,
    },
    AwayTheme {
        id: "diamond-king",
        label: "ui-options-away-theme-diamond-king",
        group: Group::Male,
        deep: c(3, 6, 18),
        accent: c(0, 145, 255),
        accent2: c(220, 240, 255),
        motif: Motif::CrownDiamond,
    },
    AwayTheme {
        id: "steel-dragon",
        label: "ui-options-away-theme-steel-dragon",
        group: Group::Male,
        deep: c(8, 10, 16),
        accent: c(70, 130, 190),
        accent2: c(190, 220, 255),
        motif: Motif::SteelDragon,
    },
    AwayTheme {
        id: "galaxy-dreamz",
        label: "ui-options-away-theme-galaxy-dreamz",
        group: Group::Everybody,
        deep: c(3, 4, 22),
        accent: c(0, 160, 255),
        accent2: c(240, 248, 255),
        motif: Motif::Stars,
    },
    AwayTheme {
        id: "ocean-dreamz",
        label: "ui-options-away-theme-ocean-dreamz",
        group: Group::Everybody,
        deep: c(2, 18, 34),
        accent: c(0, 180, 230),
        accent2: c(180, 240, 255),
        motif: Motif::Waves,
    },
    AwayTheme {
        id: "rose-diamond",
        label: "ui-options-away-theme-rose-diamond",
        group: Group::Everybody,
        deep: c(5, 8, 30),
        accent: c(30, 140, 255),
        accent2: c(215, 238, 255),
        motif: Motif::RoseDiamond,
    },
];

/// The theme an id names; Diamond Dream for anything unknown.
pub fn theme(id: &str) -> &'static AwayTheme {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(2_654_435_761);
    x ^= x >> 15;
    (x % 10_000) as f32 / 10_000.0
}

fn fade(color: Color32, strength: f32) -> Color32 {
    let [r, g, b, a] = color.to_array();
    Color32::from_rgba_unmultiplied(r, g, b, (f32::from(a) * strength.clamp(0.0, 1.0)) as u8)
}

fn draw_diamond(painter: &egui::Painter, pos: Pos2, size: f32, main: Color32, light: Color32) {
    let pts = vec![
        Pos2::new(pos.x, pos.y - size),
        Pos2::new(pos.x + size * 0.7, pos.y),
        Pos2::new(pos.x, pos.y + size),
        Pos2::new(pos.x - size * 0.7, pos.y),
    ];
    painter.add(egui::Shape::convex_polygon(pts, main, Stroke::new(1.0, light)));
}

fn draw_rose(painter: &egui::Painter, pos: Pos2, size: f32, main: Color32, light: Color32) {
    for ring in 0..3 {
        painter.circle_stroke(
            pos,
            size * (1.0 - ring as f32 * 0.28),
            Stroke::new(1.6, if ring == 1 { light } else { main }),
        );
    }
    painter.circle_filled(pos, size * 0.18, light);
}

fn draw_crown(painter: &egui::Painter, pos: Pos2, size: f32, main: Color32, light: Color32) {
    let w = size * 1.5;
    let pts = vec![
        Pos2::new(pos.x - w / 2.0, pos.y + size * 0.5),
        Pos2::new(pos.x - w / 2.0, pos.y - size * 0.4),
        Pos2::new(pos.x - w / 6.0, pos.y),
        Pos2::new(pos.x, pos.y - size * 0.8),
        Pos2::new(pos.x + w / 6.0, pos.y),
        Pos2::new(pos.x + w / 2.0, pos.y - size * 0.4),
        Pos2::new(pos.x + w / 2.0, pos.y + size * 0.5),
    ];
    painter.add(egui::Shape::convex_polygon(pts, main, Stroke::new(1.0, light)));
    // a diamond point on the middle spike
    draw_diamond(painter, Pos2::new(pos.x, pos.y - size * 0.95), size * 0.22, light, light);
}

/// Paint a theme over `rect`: edge vignette in its deep colour
/// (centre clear), its motif drifting with `t` seconds, at
/// `strength` 0..1 (the overlay's fade-in; 1 for thumbnails,
/// which also get the deep ground filled).
pub fn paint(painter: &egui::Painter, rect: Rect, theme: &AwayTheme, t: f32, strength: f32, fill_ground: bool) {
    let painter = painter.with_clip_rect(rect);
    if fill_ground {
        painter.rect_filled(rect, 0.0, theme.deep); // theme-guard: content — Away theme preview
        // a soft accent glow from one corner
        for i in 0..6 {
            let r = rect.width() * (0.9 - i as f32 * 0.13);
            painter.circle_filled(
                Pos2::new(rect.left() + rect.width() * 0.15, rect.top() + rect.height() * 0.1),
                r,
                fade(theme.accent.gamma_multiply(0.05), strength),
            );
        }
    }
    // vignette bands deepening toward each edge
    let bands = 14;
    let depth = (rect.width().min(rect.height()) * 0.22).max(18.0);
    for i in 0..bands {
        let f = i as f32 / bands as f32;
        let alpha = (120.0 * (1.0 - f) * (1.0 - f) * strength) as u8;
        if alpha == 0 {
            continue;
        }
        let [r, g, b, _] = theme.deep.to_array();
        let color = Color32::from_rgba_unmultiplied(r, g, b, alpha); // theme-guard: content — Away theme vignette
        let inset = depth * f;
        let band = depth / bands as f32 + 1.0;
        let rr = rect.shrink(inset);
        painter.rect_filled(Rect::from_min_max(rr.min, egui::pos2(rr.max.x, rr.min.y + band)), 0.0, color);
        painter.rect_filled(Rect::from_min_max(egui::pos2(rr.min.x, rr.max.y - band), rr.max), 0.0, color);
        painter.rect_filled(Rect::from_min_max(rr.min, egui::pos2(rr.min.x + band, rr.max.y)), 0.0, color);
        painter.rect_filled(Rect::from_min_max(egui::pos2(rr.max.x - band, rr.min.y), rr.max), 0.0, color);
    }
    // the motif, drifting
    let count = if fill_ground { 14 } else { 34 };
    for i in 0..count {
        let seed = i as u32 * 7 + 3;
        let speed = 0.012 + hash(seed + 1) * 0.02;
        let y = (hash(seed + 2) + t * speed).fract();
        let sway = (t * 0.35 + hash(seed + 3) * 6.28).sin() * rect.width() * 0.012;
        let x = rect.left() + hash(seed) * rect.width() + sway;
        let pos = Pos2::new(x, rect.top() + y * rect.height());
        let size = (5.0 + hash(seed + 4) * 11.0) * (rect.height() / 700.0).clamp(0.45, 1.4);
        let twinkle = 0.55 + 0.45 * (t * 1.4 + hash(seed + 5) * 6.28).sin().abs();
        let main = fade(theme.accent.gamma_multiply(0.75 * twinkle), strength);
        let light = fade(theme.accent2.gamma_multiply(0.8 * twinkle), strength);
        match theme.motif {
            Motif::Diamonds | Motif::Carbon => draw_diamond(&painter, pos, size, main, light),
            Motif::Roses => draw_rose(&painter, pos, size, main, light),
            Motif::Butterflies => {
                let flap = 0.55 + 0.45 * (t * 5.0 + hash(seed) * 6.28).sin().abs();
                for side in [-1.0_f32, 1.0] {
                    painter.circle_filled(Pos2::new(pos.x + side * size * 0.55 * flap, pos.y - size * 0.3), size * 0.5, main);
                    painter.circle_filled(
                        Pos2::new(pos.x + side * size * 0.45 * flap, pos.y + size * 0.35),
                        size * 0.38,
                        light,
                    );
                }
                painter.line_segment(
                    [Pos2::new(pos.x, pos.y - size * 0.6), Pos2::new(pos.x, pos.y + size * 0.7)],
                    Stroke::new(1.6, light),
                );
            }
            Motif::Velvet => {
                painter.circle_filled(pos, size * 1.7, fade(theme.accent.gamma_multiply(0.10 * twinkle), strength));
                painter.circle_filled(pos, size * 0.35, light);
            }
            Motif::Crown => draw_crown(&painter, pos, size, main, light),
            Motif::Street => {
                for k in 0..2 {
                    let y = pos.y + k as f32 * size * 0.7;
                    painter.line_segment(
                        [Pos2::new(pos.x - size, y), Pos2::new(pos.x, y + size * 0.6)],
                        Stroke::new(2.4, main),
                    );
                    painter.line_segment(
                        [Pos2::new(pos.x, y + size * 0.6), Pos2::new(pos.x + size, y)],
                        Stroke::new(2.4, main),
                    );
                }
            }
            Motif::Neon => {
                let h = size * 2.6;
                painter.line_segment(
                    [Pos2::new(pos.x, pos.y - h / 2.0), Pos2::new(pos.x, pos.y + h / 2.0)],
                    Stroke::new(3.0, main),
                );
                painter.line_segment(
                    [Pos2::new(pos.x, pos.y - h / 2.0), Pos2::new(pos.x, pos.y + h / 2.0)],
                    Stroke::new(1.2, light),
                );
            }
            Motif::Smoke => {
                // smoke rises: flip the drift
                let rise = Pos2::new(pos.x, rect.bottom() - y * rect.height());
                painter.circle_filled(rise, size * 2.0, fade(theme.accent.gamma_multiply(0.07 * twinkle), strength));
                painter.circle_filled(rise, size * 1.1, fade(theme.accent2.gamma_multiply(0.05 * twinkle), strength));
            }
            Motif::CrownDiamond => {
                if i % 2 == 0 {
                    draw_crown(&painter, pos, size * 1.15, main, light);
                } else {
                    draw_diamond(&painter, pos, size * 0.8, light, main);
                }
            }
            Motif::SteelDragon => {
                // steel-blue smoke rises behind three claw slashes
                let rise = Pos2::new(pos.x, rect.bottom() - y * rect.height());
                painter.circle_filled(rise, size * 2.0, fade(theme.accent.gamma_multiply(0.08 * twinkle), strength));
                painter.circle_filled(rise, size * 1.1, fade(theme.accent2.gamma_multiply(0.05 * twinkle), strength));
                if i % 3 == 0 {
                    for k in -1..=1 {
                        let off = k as f32 * size * 0.55;
                        painter.line_segment(
                            [
                                Pos2::new(rise.x + off - size * 0.35, rise.y - size * 0.9),
                                Pos2::new(rise.x + off + size * 0.35, rise.y + size * 0.9),
                            ],
                            Stroke::new(2.2, light),
                        );
                    }
                }
            }
            Motif::Stars => {
                // a four-point sparkle: two crossed thin diamonds
                draw_diamond(&painter, pos, size * 1.25, light, main);
                let pts = vec![
                    Pos2::new(pos.x - size * 1.25, pos.y),
                    Pos2::new(pos.x, pos.y - size * 0.28),
                    Pos2::new(pos.x + size * 1.25, pos.y),
                    Pos2::new(pos.x, pos.y + size * 0.28),
                ];
                painter.add(egui::Shape::convex_polygon(pts, main, Stroke::new(0.8, light)));
                painter.circle_filled(pos, size * 0.16, light);
            }
            Motif::Waves => {
                for row in 0..2 {
                    let base = pos.y + row as f32 * size * 0.8;
                    let pts: Vec<Pos2> = (0..=12)
                        .map(|k| {
                            let f = k as f32 / 12.0;
                            Pos2::new(
                                pos.x - size * 1.6 + f * size * 3.2,
                                base + (f * 6.28 + t * 1.2 + hash(seed) * 6.28).sin() * size * 0.28,
                            )
                        })
                        .collect();
                    painter.add(egui::Shape::line(
                        pts,
                        Stroke::new(2.0, if row == 0 { main } else { light }),
                    ));
                }
            }
            Motif::RoseDiamond => {
                if i % 2 == 0 {
                    draw_rose(&painter, pos, size, main, light);
                } else {
                    draw_diamond(&painter, pos, size * 0.85, light, main);
                }
            }
            Motif::MoonRose => {
                if i % 2 == 0 {
                    // a crescent: a thick arc, open to the right
                    let pts: Vec<Pos2> = (0..=16)
                        .map(|k| {
                            let a = 0.7 + k as f32 / 16.0 * (6.28 - 1.4);
                            Pos2::new(pos.x + a.cos() * size, pos.y + a.sin() * size)
                        })
                        .collect();
                    painter.add(egui::Shape::line(pts, Stroke::new(2.4, light)));
                    draw_diamond(
                        &painter,
                        Pos2::new(pos.x + size * 0.75, pos.y - size * 0.45),
                        size * 0.3,
                        main,
                        light,
                    );
                } else {
                    draw_rose(&painter, pos, size * 0.9, main, light);
                }
            }
        }
    }
    if theme.motif == Motif::Carbon {
        // carbon weave: faint diagonal lines
        let step = 26.0;
        let mut x = rect.left() - rect.height();
        while x < rect.right() {
            painter.line_segment(
                [Pos2::new(x, rect.bottom()), Pos2::new(x + rect.height(), rect.top())],
                Stroke::new(1.0, fade(theme.accent.gamma_multiply(0.10), strength)),
            );
            x += step;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_id_resolves_and_unknown_falls_back_to_diamond_dream() {
        for theme in THEMES {
            assert_eq!(theme(theme.id).id, theme.id);
        }
        assert_eq!(theme("no-such-theme").id, "diamond");
        assert_eq!(theme("").id, "diamond");
        assert_eq!(THEMES[0].id, "diamond");
    }

    #[test]
    fn ids_and_labels_are_unique_and_groups_are_balanced() {
        for (i, a) in THEMES.iter().enumerate() {
            for b in &THEMES[i + 1..] {
                assert_ne!(a.id, b.id);
                assert_ne!(a.label, b.label);
            }
        }
        let count = |g: Group| THEMES.iter().filter(|t| t.group == g).count();
        assert!(count(Group::Female) >= 5);
        assert!(count(Group::Male) >= 5);
        assert!(count(Group::Everybody) >= 5);
    }
}
