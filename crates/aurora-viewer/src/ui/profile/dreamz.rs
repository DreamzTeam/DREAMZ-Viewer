//! DREAMZ profile themes (MySpace-style cute animated profiles, v1).
//!
//! Second Life profiles have no theme field, and DreamzTeam runs no
//! server, so a theme travels inside the profile's own About text as one
//! small marker line, e.g.
//! `[dreamz-profile theme=blue-roses sparkles=1 script=1 badge=crown status=Luxury_Ink]`
//! DREAMZ reads the marker, hides it from the About it draws, and renders
//! the animated theme; other viewers simply show that one line as text.
//! No HTML, no scripts, nothing fetched: the marker only names a built-in
//! theme and a few on/off choices, so it cannot inject content into the
//! web profile or another resident's viewer.

use egui::Color32;

/// One built-in profile theme: accent colours for the wash, frame,
/// sparkles and marquee strip of the profile window.
#[derive(Debug, PartialEq)]
pub(super) struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub accent: Color32,
    pub accent2: Color32,
    /// Translucent wash over the window (r, g, b, a, unmultiplied).
    pub wash: (u8, u8, u8, u8),
}

pub(super) const THEMES: &[Theme] = &[
    Theme {
        id: "blue-roses",
        name: "Blue Roses",
        accent: Color32::from_rgb(0, 145, 255),
        accent2: Color32::from_rgb(191, 230, 255),
        wash: (0, 90, 200, 34),
    },
    Theme {
        id: "pink-glitter",
        name: "Pink Glitter",
        accent: Color32::from_rgb(255, 92, 184),
        accent2: Color32::from_rgb(255, 205, 235),
        wash: (220, 40, 140, 30),
    },
    Theme {
        id: "gold-luxe",
        name: "Gold Luxe",
        accent: Color32::from_rgb(232, 184, 75),
        accent2: Color32::from_rgb(255, 240, 200),
        wash: (190, 140, 30, 30),
    },
    Theme {
        id: "purple-haze",
        name: "Purple Haze",
        accent: Color32::from_rgb(168, 92, 255),
        accent2: Color32::from_rgb(230, 210, 255),
        wash: (120, 50, 220, 32),
    },
    Theme {
        id: "mint-fresh",
        name: "Mint Fresh",
        accent: Color32::from_rgb(45, 220, 180),
        accent2: Color32::from_rgb(200, 255, 240),
        wash: (20, 180, 140, 28),
    },
    Theme {
        id: "red-carpet",
        name: "Red Carpet",
        accent: Color32::from_rgb(240, 60, 80),
        accent2: Color32::from_rgb(255, 205, 205),
        wash: (200, 30, 50, 30),
    },
];

impl Theme {
    pub fn wash_color(&self) -> Color32 {
        let (r, g, b, a) = self.wash;
        Color32::from_rgba_unmultiplied(r, g, b, a)
    }
}

pub(super) fn theme(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.id == id)
}

/// The sticker badges a profile can wear next to its name.
pub(super) const BADGES: &[(&str, &str)] = &[
    ("none", "None"),
    ("crown", "👑 Crown"),
    ("diamond", "💎 Diamond"),
    ("rose", "🌹 Rose"),
    ("star", "⭐ Star"),
    ("heart", "💙 Heart"),
    ("butterfly", "🦋 Butterfly"),
];

pub(super) fn badge_glyph(id: &str) -> Option<&'static str> {
    match id {
        "crown" => Some("👑"),
        "diamond" => Some("💎"),
        "rose" => Some("🌹"),
        "star" => Some("⭐"),
        "heart" => Some("💙"),
        "butterfly" => Some("🦋"),
        _ => None,
    }
}

/// A resident's chosen DREAMZ profile style, parsed from the marker.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Style {
    pub theme: &'static Theme,
    pub sparkles: bool,
    pub script: bool,
    pub badge: String,
    /// Marquee status line (MySpace mood), spaces restored.
    pub status: String,
}

const MARKER: &str = "[dreamz-profile";

/// The style an About text declares, if any. Unknown themes/keys are
/// ignored, so a marker from a newer DREAMZ never breaks an older one.
pub(super) fn parse(about: &str) -> Option<Style> {
    let start = about.find(MARKER)?;
    let rest = &about[start + MARKER.len()..];
    let end = rest.find(']')?;
    let mut style = Style {
        theme: &THEMES[0],
        sparkles: true,
        script: true,
        badge: "none".into(),
        status: String::new(),
    };
    let mut themed = false;
    for pair in rest[..end].split_whitespace() {
        let Some((key, value)) = pair.split_once('=') else { continue };
        match key {
            "theme" => {
                if let Some(t) = theme(value) {
                    style.theme = t;
                    themed = true;
                }
            }
            "sparkles" => style.sparkles = value != "0",
            "script" => style.script = value != "0",
            "badge" if badge_glyph(value).is_some() => style.badge = value.into(),
            "status" => style.status = value.replace('_', " ").chars().take(48).collect(),
            _ => {}
        }
    }
    themed.then_some(style)
}

/// The About text with the marker line removed, for drawing.
pub(super) fn strip(about: &str) -> String {
    let Some(start) = about.find(MARKER) else {
        return about.to_owned();
    };
    let Some(rel_end) = about[start..].find(']') else {
        return about.to_owned();
    };
    let mut out = String::with_capacity(about.len());
    out.push_str(about[..start].trim_end());
    let tail = about[start + rel_end + 1..].trim_start_matches(['\n', '\r']);
    if !tail.is_empty() {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(tail);
    }
    out
}

/// The About text carrying `style` (or no marker when `None`): the old
/// marker is replaced, the resident's own words are kept as they are.
pub(super) fn apply(about: &str, style: Option<&Style>) -> String {
    let base = strip(about);
    let Some(style) = style else { return base };
    let status: String = style
        .status
        .trim()
        .chars()
        .take(48)
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .filter(|c| !matches!(c, '[' | ']' | '='))
        .collect();
    let marker = format!(
        "{MARKER} theme={} sparkles={} script={} badge={} status={status}]",
        style.theme.id,
        u8::from(style.sparkles),
        u8::from(style.script),
        style.badge,
    );
    if base.trim().is_empty() {
        marker
    } else {
        format!("{}\n\n{marker}", base.trim_end())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_round_trips_and_strips() {
        let style = Style {
            theme: theme("pink-glitter").unwrap(),
            sparkles: true,
            script: false,
            badge: "crown".into(),
            status: "Luxury Ink forever".into(),
        };
        let about = apply("Hello world", Some(&style));
        assert!(about.starts_with("Hello world"));
        let parsed = parse(&about).unwrap();
        assert_eq!(parsed.theme.id, "pink-glitter");
        assert!(parsed.sparkles && !parsed.script);
        assert_eq!(parsed.badge, "crown");
        assert_eq!(parsed.status, "Luxury Ink forever");
        assert_eq!(strip(&about), "Hello world");
        // re-applying replaces, never stacks markers
        let again = apply(&about, Some(&style));
        assert_eq!(again.matches(MARKER).count(), 1);
        assert_eq!(apply(&about, None), "Hello world");
    }

    #[test]
    fn unknown_theme_is_no_theme() {
        assert!(parse("[dreamz-profile theme=nope]").is_none());
        assert!(parse("plain about").is_none());
    }
}
