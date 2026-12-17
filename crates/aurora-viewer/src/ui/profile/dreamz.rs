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
    /// Picker group: "For Her" or "For Him".
    pub group: &'static str,
    pub accent: Color32,
    pub accent2: Color32,
    /// Translucent wash over the window (r, g, b, a, unmultiplied).
    pub wash: (u8, u8, u8, u8),
}

pub(super) const THEMES: &[Theme] = &[
    Theme {
        id: "blue-roses",
        name: "Blue Roses",
        group: "For Her",
        accent: Color32::from_rgb(0, 145, 255),
        accent2: Color32::from_rgb(191, 230, 255),
        wash: (0, 90, 200, 34),
    },
    Theme {
        id: "pink-glitter",
        name: "Pink Glitter",
        group: "For Her",
        accent: Color32::from_rgb(255, 92, 184),
        accent2: Color32::from_rgb(255, 205, 235),
        wash: (220, 40, 140, 30),
    },
    Theme {
        id: "gold-luxe",
        name: "Gold Luxe",
        group: "For Her",
        accent: Color32::from_rgb(232, 184, 75),
        accent2: Color32::from_rgb(255, 240, 200),
        wash: (190, 140, 30, 30),
    },
    Theme {
        id: "purple-haze",
        name: "Purple Haze",
        group: "For Her",
        accent: Color32::from_rgb(168, 92, 255),
        accent2: Color32::from_rgb(230, 210, 255),
        wash: (120, 50, 220, 32),
    },
    Theme {
        id: "mint-fresh",
        name: "Mint Fresh",
        group: "For Her",
        accent: Color32::from_rgb(45, 220, 180),
        accent2: Color32::from_rgb(200, 255, 240),
        wash: (20, 180, 140, 28),
    },
    Theme {
        id: "red-carpet",
        name: "Red Carpet",
        group: "For Her",
        accent: Color32::from_rgb(240, 60, 80),
        accent2: Color32::from_rgb(255, 205, 205),
        wash: (200, 30, 50, 30),
    },
    Theme {
        id: "carbon-black",
        name: "Carbon Black",
        group: "For Him",
        accent: Color32::from_rgb(225, 6, 0),
        accent2: Color32::from_rgb(255, 210, 205),
        wash: (120, 10, 5, 32),
    },
    Theme {
        id: "midnight-steel",
        name: "Midnight Steel",
        group: "For Him",
        accent: Color32::from_rgb(91, 141, 184),
        accent2: Color32::from_rgb(215, 230, 245),
        wash: (40, 70, 110, 32),
    },
    Theme {
        id: "royal-king",
        name: "Royal King",
        group: "For Him",
        accent: Color32::from_rgb(212, 175, 55),
        accent2: Color32::from_rgb(250, 235, 190),
        wash: (150, 120, 25, 32),
    },
    Theme {
        id: "cyber-blue",
        name: "Cyber Blue",
        group: "For Him",
        accent: Color32::from_rgb(0, 229, 255),
        accent2: Color32::from_rgb(200, 250, 255),
        wash: (0, 110, 150, 32),
    },
    Theme {
        id: "army-olive",
        name: "Army Olive",
        group: "For Him",
        accent: Color32::from_rgb(163, 184, 107),
        accent2: Color32::from_rgb(232, 242, 205),
        wash: (80, 100, 45, 30),
    },
    Theme {
        id: "crimson-night",
        name: "Crimson Night",
        group: "For Him",
        accent: Color32::from_rgb(255, 51, 85),
        accent2: Color32::from_rgb(255, 215, 222),
        wash: (150, 20, 45, 32),
    },
];

impl Style {
    /// Visible wash strength. Light is the default and must actually
    /// read as a design (the .16 light wash was ~10/255 behind opaque
    /// cards, so only the animation showed); Full is stronger but
    /// still translucent enough to read text through.
    pub fn wash_alpha(&self) -> u8 {
        match self.filter {
            0 => 0,
            2 => 56,
            _ => 26,
        }
    }
    /// Own-texture background strength in the visible design layer.
    pub fn background_alpha(&self) -> u8 {
        match self.filter {
            0 => 36,
            2 => 96,
            _ => 64,
        }
    }
}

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
    ("swords", "⚔ Swords"),
    ("fire", "🔥 Fire"),
    ("shield", "🛡 Shield"),
    ("skull", "💀 Skull"),
];

pub(super) fn badge_glyph(id: &str) -> Option<&'static str> {
    match id {
        "crown" => Some("👑"),
        "diamond" => Some("💎"),
        "rose" => Some("🌹"),
        "star" => Some("⭐"),
        "heart" => Some("💙"),
        "butterfly" => Some("🦋"),
        "swords" => Some("⚔"),
        "fire" => Some("🔥"),
        "shield" => Some("🛡"),
        "skull" => Some("💀"),
        _ => None,
    }
}

/// Animated overlay styles a profile can wear (MySpace glitter, DREAMZ way).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Animation {
    None,
    Sparkles,
    Diamonds,
    Butterflies,
    Hearts,
    Stars,
    Petals,
    Glitter,
    Bubbles,
}

pub(super) const ANIMATIONS: &[(Animation, &str, &str)] = &[
    (Animation::None, "none", "None"),
    (Animation::Sparkles, "sparkles", "✦ Sparkles"),
    (Animation::Diamonds, "diamonds", "💎 Falling diamonds"),
    (Animation::Butterflies, "butterflies", "🦋 Butterflies"),
    (Animation::Hearts, "hearts", "💙 Hearts"),
    (Animation::Stars, "stars", "⭐ Stars"),
    (Animation::Petals, "petals", "🌹 Rose petals"),
    (Animation::Glitter, "glitter", "✨ Glitter rain"),
    (Animation::Bubbles, "bubbles", "🫧 Bubbles"),
];

impl Animation {
    pub fn id(self) -> &'static str {
        ANIMATIONS
            .iter()
            .find(|(a, _, _)| *a == self)
            .map(|(_, id, _)| *id)
            .unwrap_or("sparkles")
    }
    pub fn from_id(id: &str) -> Option<Self> {
        ANIMATIONS.iter().find(|(_, i, _)| *i == id).map(|(a, _, _)| *a)
    }
}

/// A resident's chosen DREAMZ profile style, parsed from the marker.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Style {
    pub theme: &'static Theme,
    pub animation: Animation,
    pub script: bool,
    pub badge: String,
    /// Marquee status line (MySpace mood), spaces restored.
    pub status: String,
    /// Colour-filter intensity over the profile: 0 off, 1 light
    /// (default), 2 full. The wash lays BEHIND the cards/text.
    pub filter: u8,
    /// The resident's own profile texture as the themed background
    /// (their standard profile picture, chosen with the texture
    /// picker; no asset id travels in the marker).
    pub background: bool,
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
        animation: Animation::Sparkles,
        script: true,
        badge: "none".into(),
        status: String::new(),
        background: false,
        filter: 1,
    };
    let mut themed = false;
    for pair in rest[..end].split_whitespace() {
        let Some((key, value)) = pair.split_once('=') else { continue };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim().trim_matches(|c| matches!(c, '"' | '\'' | ','));
        match key.as_str() {
            "theme" => {
                if let Some(t) = theme(&value.to_ascii_lowercase().replace('_', "-")) {
                    style.theme = t;
                    themed = true;
                }
            }
            // legacy markers: sparkles=0 meant no animation
            "sparkles" if value == "0" => style.animation = Animation::None,
            "anim" => {
                if let Some(a) = Animation::from_id(&value.to_ascii_lowercase()) {
                    style.animation = a;
                }
            }
            "script" => style.script = value != "0",
            "badge" if badge_glyph(&value.to_ascii_lowercase()).is_some() => style.badge = value.to_ascii_lowercase(),
            "status" => style.status = value.replace('_', " ").chars().take(48).collect(),
            "bg" => style.background = value != "0",
            "filter" => {
                style.filter = match value {
                    "off" | "0" => 0,
                    "full" | "2" => 2,
                    _ => 1,
                }
            }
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
        "{MARKER} theme={} anim={} script={} badge={} bg={} filter={} status={status}]",
        style.theme.id,
        style.animation.id(),
        u8::from(style.script),
        style.badge,
        u8::from(style.background),
        ["off", "light", "full"][usize::from(style.filter.min(2))],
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
            animation: Animation::Butterflies,
            script: false,
            badge: "crown".into(),
            status: "Luxury Ink forever".into(),
            background: true,
            filter: 0,
        };
        let about = apply("Hello world", Some(&style));
        assert!(about.starts_with("Hello world"));
        let parsed = parse(&about).unwrap();
        assert_eq!(parsed.theme.id, "pink-glitter");
        assert_eq!(parsed.animation, Animation::Butterflies);
        assert!(!parsed.script);
        // legacy sparkles=0 marker still parses as no animation
        assert_eq!(
            parse("[dreamz-profile theme=blue-roses sparkles=0]").unwrap().animation,
            Animation::None
        );
        assert_eq!(parsed.badge, "crown");
        assert_eq!(parsed.status, "Luxury Ink forever");
        assert!(parsed.background);
        // markers written before bg= parse with the background off
        assert!(!parse("[dreamz-profile theme=blue-roses]").unwrap().background);
        assert_eq!(parsed.filter, 0);
        // markers written before filter= default to light, never full
        assert_eq!(parse("[dreamz-profile theme=blue-roses]").unwrap().filter, 1);
        assert_eq!(strip(&about), "Hello world");
        // re-applying replaces, never stacks markers
        let again = apply(&about, Some(&style));
        assert_eq!(again.matches(MARKER).count(), 1);
        assert_eq!(apply(&about, None), "Hello world");
    }

    #[test]
    fn male_theme_marker_parses() {
        let style = parse("[dreamz-profile theme=royal-king badge=swords]").unwrap();
        assert_eq!(style.theme.group, "For Him");
        assert_eq!(style.badge, "swords");
    }

    #[test]
    fn unknown_theme_is_no_theme() {
        assert!(parse("[dreamz-profile theme=nope]").is_none());
        // hand-edited / older markers still read (case, underscores)
        let s = parse("[dreamz-profile THEME=Pink_Glitter Badge=CROWN]").unwrap();
        assert_eq!(s.theme.id, "pink-glitter");
        assert_eq!(s.badge, "crown");
        // Light (the default) is a visible design, not ~10/255
        assert!(s.wash_alpha() >= 24 && s.background_alpha() >= 60);
        let mut off = s.clone();
        off.filter = 0;
        assert_eq!(off.wash_alpha(), 0);
        assert!(parse("plain about").is_none());
    }
}
