//! Light mode (Preferences › Appearance › Skin › Light mode): the whole
//! in-world interface on light surfaces with dark text, for people who
//! want light mode instead of DREAMZ's glossy black dark mode. Dark stays
//! the default. The accent and tab colours the user picked
//! (`crate::interface_colors`) still apply on top; only the surfaces and
//! text swap, so a pink accent stays pink, just on a light ground. High
//! contrast (`crate::high_contrast`) still wins over both: its colours
//! are measured for poor vision.
//!
//! The choice is process-wide (`set`), read where the palette is built
//! (`Theme::palette_for`), before the colour blindness adaptation.

use crate::theme::{Palette, hex};
use std::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(false);

/// Whether the interface uses the light palette from now on (the palette
/// is built again by its users).
pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub fn current() -> bool {
    ON.load(Ordering::Relaxed)
}

/// `AURORA_DEMO_LIGHT=1|0` (demo mode only): this run's choice, never
/// saved in the settings.
pub fn demo_override() -> Option<bool> {
    match std::env::var("AURORA_DEMO_LIGHT").ok()?.trim() {
        "1" | "on" | "light" => Some(true),
        "0" | "off" | "dark" => Some(false),
        _ => None,
    }
}

/// The light palette: DREAMZ electric blue on ice-white surfaces, dark
/// navy text. Accents and state colours are darkened from the dark
/// skin's so they still read on a light ground.
pub fn palette() -> Palette {
    Palette {
        violet: hex("#0077E6"),
        indigo: hex("#0057D9"),
        teal: hex("#0077A8"),
        navy: hex("#D6E2F2"),
        panel: hex("#F4F7FC"),
        bar: hex("#E8EEF7"),
        field: hex("#FFFFFF"),
        raised: hex("#DCE6F2"),
        violet_light: hex("#2E9BFF"),
        violet_pale: hex("#D9EDFF"),
        ink: hex("#101C2E"),
        muted: hex("#3D4E66"),
        muted_dim: hex("#64748F"),
        amber: hex("#9A6B00"),
        rose: hex("#1D6FE0"),
        danger: hex("#C62828"),
        success: hex("#1B7A43"),
        warn: hex("#B85C00"),
        danger_dim: hex("#C62828"),
        indigo_light: hex("#2E7CD6"),
        axis_z: hex("#2E7CD6"),
        marks: crate::theme::Marks {
            violet: hex("#0077E6"),
            violet_light: hex("#2E9BFF"),
            violet_pale: hex("#D9EDFF"),
            indigo_light: hex("#2E7CD6"),
            navy: hex("#B9CFEA"),
        },
        on_accent: hex("#FFFFFF"),
        tab: hex("#0077E6"),
        panel_alpha: 235,
        high_contrast: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: egui::Color32) -> f32 {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }

    fn contrast(a: egui::Color32, b: egui::Color32) -> f32 {
        let (hi, lo) = (luminance(a).max(luminance(b)), luminance(a).min(luminance(b)));
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn light_palette_text_reads_on_its_surfaces() {
        let p = palette();
        for surface in [p.panel, p.bar, p.field, p.raised] {
            assert!(contrast(p.ink, surface) >= 7.0, "ink on {surface:?}");
            assert!(contrast(p.muted, surface) >= 4.5, "muted on {surface:?}");
        }
        assert!(contrast(p.on_accent, p.violet) >= 3.0);
    }
}
