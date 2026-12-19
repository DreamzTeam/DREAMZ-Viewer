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
    /// Deep end of the full-window background gradient (MySpace page
    /// background, not just an outline): the theme colour, dark
    /// enough that white text stays readable over it.
    pub deep: Color32,
    /// The pattern scattered over the whole background (glitter for
    /// Pink Glitter, petals for Blue Roses, ...), so a theme reads
    /// as its name on every tab.
    pub pattern: Pattern,
}

/// Background pattern a theme scatters over the whole profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pattern {
    Glitter,
    Petals,
    Diamonds,
    Stars,
    Bubbles,
    Hearts,
    Stripes,
    Grid,
    /// Actual roses / butterflies scattered over the background.
    Roses,
    Butterflies,
    /// Masculine patterns: flames, lightning, smoke, chains,
    /// carbon weave and skulls.
    Flames,
    Lightning,
    Smoke,
    Chains,
    Carbon,
    Skulls,
}

pub(super) const THEMES: &[Theme] = &[
    Theme {
        id: "blue-roses",
        name: "Blue Roses",
        group: "For Her",
        accent: Color32::from_rgb(0, 145, 255),
        accent2: Color32::from_rgb(191, 230, 255),
        wash: (0, 90, 200, 34),
        deep: Color32::from_rgb(4, 24, 64),
        pattern: Pattern::Petals,
    },
    Theme {
        id: "pink-glitter",
        name: "Pink Glitter",
        group: "For Her",
        accent: Color32::from_rgb(255, 92, 184),
        accent2: Color32::from_rgb(255, 205, 235),
        wash: (220, 40, 140, 30),
        deep: Color32::from_rgb(74, 6, 48),
        pattern: Pattern::Glitter,
    },
    Theme {
        id: "gold-luxe",
        name: "Gold Luxe",
        group: "For Her",
        accent: Color32::from_rgb(232, 184, 75),
        accent2: Color32::from_rgb(255, 240, 200),
        wash: (190, 140, 30, 30),
        deep: Color32::from_rgb(58, 40, 4),
        pattern: Pattern::Diamonds,
    },
    Theme {
        id: "purple-haze",
        name: "Purple Haze",
        group: "For Her",
        accent: Color32::from_rgb(168, 92, 255),
        accent2: Color32::from_rgb(230, 210, 255),
        wash: (120, 50, 220, 32),
        deep: Color32::from_rgb(36, 10, 66),
        pattern: Pattern::Stars,
    },
    Theme {
        id: "mint-fresh",
        name: "Mint Fresh",
        group: "For Her",
        accent: Color32::from_rgb(45, 220, 180),
        accent2: Color32::from_rgb(200, 255, 240),
        wash: (20, 180, 140, 28),
        deep: Color32::from_rgb(4, 48, 40),
        pattern: Pattern::Bubbles,
    },
    Theme {
        id: "red-carpet",
        name: "Red Carpet",
        group: "For Her",
        accent: Color32::from_rgb(240, 60, 80),
        accent2: Color32::from_rgb(255, 205, 205),
        wash: (200, 30, 50, 30),
        deep: Color32::from_rgb(64, 6, 16),
        pattern: Pattern::Hearts,
    },
    Theme {
        id: "carbon-black",
        name: "Carbon Black",
        group: "For Him",
        accent: Color32::from_rgb(225, 6, 0),
        accent2: Color32::from_rgb(255, 210, 205),
        wash: (120, 10, 5, 32),
        deep: Color32::from_rgb(26, 8, 8),
        pattern: Pattern::Stripes,
    },
    Theme {
        id: "midnight-steel",
        name: "Midnight Steel",
        group: "For Him",
        accent: Color32::from_rgb(91, 141, 184),
        accent2: Color32::from_rgb(215, 230, 245),
        wash: (40, 70, 110, 32),
        deep: Color32::from_rgb(10, 22, 40),
        pattern: Pattern::Grid,
    },
    Theme {
        id: "royal-king",
        name: "Royal King",
        group: "For Him",
        accent: Color32::from_rgb(212, 175, 55),
        accent2: Color32::from_rgb(250, 235, 190),
        wash: (150, 120, 25, 32),
        deep: Color32::from_rgb(48, 36, 6),
        pattern: Pattern::Diamonds,
    },
    Theme {
        id: "cyber-blue",
        name: "Cyber Blue",
        group: "For Him",
        accent: Color32::from_rgb(0, 229, 255),
        accent2: Color32::from_rgb(200, 250, 255),
        wash: (0, 110, 150, 32),
        deep: Color32::from_rgb(2, 32, 48),
        pattern: Pattern::Grid,
    },
    Theme {
        id: "army-olive",
        name: "Army Olive",
        group: "For Him",
        accent: Color32::from_rgb(163, 184, 107),
        accent2: Color32::from_rgb(232, 242, 205),
        wash: (80, 100, 45, 30),
        deep: Color32::from_rgb(30, 38, 14),
        pattern: Pattern::Stripes,
    },
    Theme {
        id: "crimson-night",
        name: "Crimson Night",
        group: "For Him",
        accent: Color32::from_rgb(255, 51, 85),
        accent2: Color32::from_rgb(255, 215, 222),
        wash: (150, 20, 45, 32),
        deep: Color32::from_rgb(52, 6, 20),
        pattern: Pattern::Hearts,
    },
    // .24 (Kela): more backgrounds beyond black -- actual roses
    // and butterflies, and lighter designs; masculine themes with
    // flames, lightning, smoke, chains, carbon and skulls. The
    // female designs above stay exactly as they were.
    Theme {
        id: "butterfly-garden",
        name: "Butterfly Garden",
        group: "For Her",
        accent: Color32::from_rgb(64, 170, 255),
        accent2: Color32::from_rgb(255, 190, 230),
        wash: (60, 140, 255, 30),
        deep: Color32::from_rgb(10, 34, 74),
        pattern: Pattern::Butterflies,
    },
    Theme {
        id: "rose-garden",
        name: "Rose Garden",
        group: "For Her",
        accent: Color32::from_rgb(255, 70, 110),
        accent2: Color32::from_rgb(255, 205, 220),
        wash: (200, 40, 80, 30),
        deep: Color32::from_rgb(66, 8, 28),
        pattern: Pattern::Roses,
    },
    Theme {
        id: "pearl-blush",
        name: "Pearl Blush",
        group: "For Her",
        accent: Color32::from_rgb(255, 150, 190),
        accent2: Color32::from_rgb(255, 240, 246),
        wash: (230, 150, 190, 34),
        deep: Color32::from_rgb(96, 52, 74),
        pattern: Pattern::Roses,
    },
    Theme {
        id: "sky-diamond",
        name: "Sky Diamond",
        group: "For Her",
        accent: Color32::from_rgb(90, 200, 255),
        accent2: Color32::from_rgb(235, 250, 255),
        wash: (90, 190, 255, 32),
        deep: Color32::from_rgb(28, 74, 110),
        pattern: Pattern::Butterflies,
    },
    Theme {
        id: "lavender-dream",
        name: "Lavender Dream",
        group: "For Her",
        accent: Color32::from_rgb(190, 150, 255),
        accent2: Color32::from_rgb(245, 238, 255),
        wash: (170, 130, 255, 32),
        deep: Color32::from_rgb(62, 44, 104),
        pattern: Pattern::Butterflies,
    },
    Theme {
        id: "flame-king",
        name: "Flame King",
        group: "For Him",
        accent: Color32::from_rgb(255, 110, 20),
        accent2: Color32::from_rgb(255, 215, 140),
        wash: (200, 80, 10, 34),
        deep: Color32::from_rgb(52, 16, 2),
        pattern: Pattern::Flames,
    },
    Theme {
        id: "lightning-storm",
        name: "Lightning Storm",
        group: "For Him",
        accent: Color32::from_rgb(255, 220, 60),
        accent2: Color32::from_rgb(220, 240, 255),
        wash: (60, 90, 200, 34),
        deep: Color32::from_rgb(8, 18, 52),
        pattern: Pattern::Lightning,
    },
    Theme {
        id: "smoke-chains",
        name: "Smoke & Chains",
        group: "For Him",
        accent: Color32::from_rgb(170, 180, 195),
        accent2: Color32::from_rgb(240, 245, 250),
        wash: (90, 100, 115, 34),
        deep: Color32::from_rgb(22, 26, 34),
        pattern: Pattern::Chains,
    },
    Theme {
        id: "carbon-skull",
        name: "Carbon Skull",
        group: "For Him",
        accent: Color32::from_rgb(200, 210, 225),
        accent2: Color32::from_rgb(255, 80, 80),
        wash: (70, 80, 95, 34),
        deep: Color32::from_rgb(14, 16, 22),
        pattern: Pattern::Skulls,
    },
    Theme {
        id: "neon-crown",
        name: "Neon Crown",
        group: "For Him",
        accent: Color32::from_rgb(0, 255, 200),
        accent2: Color32::from_rgb(255, 220, 90),
        wash: (0, 160, 140, 32),
        deep: Color32::from_rgb(2, 40, 36),
        pattern: Pattern::Carbon,
    },
    Theme {
        id: "skull-rose",
        name: "Skull & Rose",
        group: "For Him",
        accent: Color32::from_rgb(230, 40, 60),
        accent2: Color32::from_rgb(235, 235, 240),
        wash: (150, 25, 45, 34),
        deep: Color32::from_rgb(34, 8, 14),
        pattern: Pattern::Roses,
    },
    Theme {
        id: "smoke-neon",
        name: "Smoke Neon",
        group: "For Him",
        accent: Color32::from_rgb(0, 180, 255),
        accent2: Color32::from_rgb(190, 220, 255),
        wash: (40, 90, 150, 34),
        deep: Color32::from_rgb(10, 24, 44),
        pattern: Pattern::Smoke,
    },
];

impl Style {
    /// Visible wash strength. Light is the default and must actually
    /// read as a design (the .16 light wash was ~10/255 behind opaque
    /// cards, so only the animation showed); Full is stronger but
    /// still translucent enough to read text through.
    pub fn wash_alpha(&self) -> u8 {
        // The tint that deepens the theme colour in the background
        // behind the cards of every tab (never over the profile --
        // Kela: "a background behind the profile, not laying on
        // top of it"). Light reads as a real pink/blue/gold design;
        // Full is MySpace-bold. Off removes only this tint: the
        // gradient, glows, pattern and own texture stay.
        match self.filter {
            0 => 0,
            2 => 104,
            _ => 58,
        }
    }
    /// Own-texture strength in the background layer (veil inverse).
    pub fn background_alpha(&self) -> u8 {
        // Own texture over the whole window, every tab.
        match self.filter {
            0 => 52,
            2 => 150,
            _ => 96,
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
    ("lightning", "⚡ Lightning"),
    ("chain", "⛓ Chain"),
    ("flame", "🔥 Flame"),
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
        "lightning" => Some("⚡"),
        "chain" => Some("⛓"),
        "flame" => Some("🔥"),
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
    /// Masculine animations (.24): rising flames, lightning
    /// strikes, drifting smoke, swinging chains, falling crowns
    /// and skulls. The female animations stay.
    Flames,
    Lightning,
    Smoke,
    Chains,
    Crowns,
    Skulls,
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
    (Animation::Flames, "flames", "🔥 Flames"),
    (Animation::Lightning, "lightning", "⚡ Lightning"),
    (Animation::Smoke, "smoke", "💨 Smoke"),
    (Animation::Chains, "chains", "⛓ Chains"),
    (Animation::Crowns, "crowns", "👑 Crowns"),
    (Animation::Skulls, "skulls", "💀 Skulls"),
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

/// Discord-style avatar decoration: a frame worn around the round
/// profile picture (animated, theme-coloured).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Frame {
    None,
    Diamonds,
    Crown,
    Roses,
    Butterflies,
    Flames,
    Neon,
    Hearts,
    Stars,
    Chains,
    Lightning,
    Smoke,
    Skull,
}

pub(super) const FRAMES: &[(Frame, &str, &str)] = &[
    (Frame::None, "none", "None"),
    (Frame::Diamonds, "diamonds", "💎 Diamond ring"),
    (Frame::Crown, "crown", "👑 Crown"),
    (Frame::Roses, "roses", "🌹 Roses"),
    (Frame::Butterflies, "butterflies", "🦋 Butterflies"),
    (Frame::Flames, "flames", "🔥 Flames"),
    (Frame::Neon, "neon", "✨ Neon glow"),
    (Frame::Hearts, "hearts", "💙 Hearts"),
    (Frame::Stars, "stars", "⭐ Stars"),
    (Frame::Chains, "chains", "⛓ Chains"),
    (Frame::Lightning, "lightning", "⚡ Lightning"),
    (Frame::Smoke, "smoke", "💨 Smoke"),
    (Frame::Skull, "skull", "💀 Skull"),
];

impl Frame {
    pub fn id(self) -> &'static str {
        FRAMES
            .iter()
            .find(|(f, _, _)| *f == self)
            .map(|(_, id, _)| *id)
            .unwrap_or("diamonds")
    }
    pub fn from_id(id: &str) -> Option<Self> {
        FRAMES.iter().find(|(_, i, _)| *i == id).map(|(f, _, _)| *f)
    }
}

/// Discord-style nameplate effect: how the display name itself is
/// dressed (gradient letters, glow, a neon plate behind it, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NameFx {
    None,
    Gradient,
    Glow,
    Plate,
    Rainbow,
    Outline,
    Flame,
    Lightning,
    Chrome,
}

pub(super) const NAME_FX: &[(NameFx, &str, &str)] = &[
    (NameFx::None, "none", "None"),
    (NameFx::Gradient, "gradient", "🌈 Gradient"),
    (NameFx::Glow, "glow", "✨ Glow"),
    (NameFx::Plate, "plate", "💎 Neon plate"),
    (NameFx::Rainbow, "rainbow", "🦋 Rainbow"),
    (NameFx::Outline, "outline", "👑 Outline"),
    (NameFx::Flame, "flame", "🔥 Flame"),
    (NameFx::Lightning, "lightning", "⚡ Lightning"),
    (NameFx::Chrome, "chrome", "⛓ Chrome"),
];

impl NameFx {
    pub fn id(self) -> &'static str {
        NAME_FX
            .iter()
            .find(|(f, _, _)| *f == self)
            .map(|(_, id, _)| *id)
            .unwrap_or("gradient")
    }
    pub fn from_id(id: &str) -> Option<Self> {
        NAME_FX.iter().find(|(_, i, _)| *i == id).map(|(f, _, _)| *f)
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
    /// .24: a background texture the resident chose/input by its
    /// asset UUID (bgtex= in the marker), drawn behind the whole
    /// profile on every tab instead of the profile picture.
    pub background_texture: Option<String>,
    /// Discord-style avatar decoration frame around the picture.
    /// Themed profiles wear the diamond ring unless they pick None
    /// (frame=none in the marker), so the effect shows at once.
    pub frame: Frame,
    /// Discord-style nameplate effect on the display name; gradient
    /// by default on a themed profile, namefx=none turns it off.
    pub name_fx: NameFx,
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
        background_texture: None,
        filter: 1,
        frame: Frame::Diamonds,
        name_fx: NameFx::Gradient,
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
            "bgtex" => {
                let v = value.to_ascii_lowercase();
                if v.len() == 36 && v.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
                    style.background_texture = Some(v);
                    style.background = true;
                }
            }
            "frame" => {
                if let Some(f) = Frame::from_id(&value.to_ascii_lowercase()) {
                    style.frame = f;
                }
            }
            "namefx" => {
                if let Some(f) = NameFx::from_id(&value.to_ascii_lowercase()) {
                    style.name_fx = f;
                }
            }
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
        "{MARKER} theme={} anim={} script={} badge={} bg={} bgtex={} filter={} frame={} namefx={} status={status}]",
        style.theme.id,
        style.animation.id(),
        u8::from(style.script),
        style.badge,
        u8::from(style.background),
        style.background_texture.as_deref().unwrap_or("none"),
        ["off", "light", "full"][usize::from(style.filter.min(2))],
        style.frame.id(),
        style.name_fx.id(),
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
            background_texture: Some("12345678-1234-1234-1234-123456789abc".into()),
            filter: 0,
            frame: Frame::Crown,
            name_fx: NameFx::Plate,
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
        assert_eq!(parsed.background_texture.as_deref(), Some("12345678-1234-1234-1234-123456789abc"));
        // markers written before bg= parse with the background off
        assert!(!parse("[dreamz-profile theme=blue-roses]").unwrap().background);
        assert_eq!(parsed.filter, 0);
        assert_eq!(parsed.frame, Frame::Crown);
        assert_eq!(parsed.name_fx, NameFx::Plate);
        // markers written before frame=/namefx= wear the defaults,
        // and an explicit none stays none
        let old = parse("[dreamz-profile theme=blue-roses]").unwrap();
        assert_eq!(old.frame, Frame::Diamonds);
        assert_eq!(old.name_fx, NameFx::Gradient);
        let off = parse("[dreamz-profile theme=blue-roses frame=none namefx=none]").unwrap();
        assert_eq!(off.frame, Frame::None);
        assert_eq!(off.name_fx, NameFx::None);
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
        assert!(s.wash_alpha() >= 48 && s.background_alpha() >= 90);
        // every theme is a real background with its pattern
        assert!(THEMES.iter().all(|t| t.deep != t.accent));
        assert_eq!(theme("pink-glitter").unwrap().pattern, Pattern::Glitter);
        let mut off = s.clone();
        off.filter = 0;
        assert_eq!(off.wash_alpha(), 0);
        assert!(parse("plain about").is_none());
    }
}
