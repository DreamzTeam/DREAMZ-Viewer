//! DREAMZ Physics panel (.32): hair / jewelry sway for our own avatar.
//!
//! A small damped spring driven by how our avatar moves: when we walk,
//! turn or stop, unrigged items on the hair points (skull) and the
//! jewelry points (chest, ears, nose) lag a little behind and settle,
//! like a pendant or loose hair would. Viewer-only: nothing is sent to
//! the simulator, so other residents see it only on items already
//! rigged for physics, or in DREAMZ with the same settings. Rigged
//! meshes follow their bones and are not swayed here.

use glam::{Quat, Vec3};
use std::collections::HashMap;
use std::time::Instant;
use uuid::Uuid;

/// Which sway an attachment point gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Hair,
    Jewelry,
}

/// The sway an attachment point gets from its name alone (the right-click
/// "Add Physics" preset overrides this per item).
pub fn kind_of(point_name: &str) -> Option<Kind> {
    let n = point_name.to_ascii_lowercase();
    if n.contains("skull") {
        Some(Kind::Hair)
    } else if n.contains("ear") || n.contains("nose") || n.contains("chest") || n.contains("neck") {
        Some(Kind::Jewelry)
    } else {
        None
    }
}

/// Whether an attachment point is a jewelry point for the Living World
/// auto-shine (.33, `Scene::rebuild_faces`): the sway jewelry points
/// (chest, neck, ears — the alt ears too — and nose) plus where rings,
/// bracelets and belly jewelry sit (ring fingers, forearms, the hands
/// at the wrists, stomach). The point is all the viewer knows, so
/// whatever else is worn on one of these shines too, and jewelry worn
/// on any other point (a rigged necklace on Avatar Center, say) does
/// not. HUD points are none of these names and are refused by the
/// caller besides.
/// Largest prim dimension (m) a jewelry piece may have and still
/// auto-shine (.34): necklaces, earrings, rings and bracelets are
/// small; a body or a top worn on Chest is not, and in .33 the whole
/// chest -- skin and sweater -- shone wet-plastic because the point
/// alone decided. The caller checks every prim of the linkset.
pub const JEWELRY_SHINE_MAX_DIM: f32 = 0.45;

pub fn jewelry_shine_size_ok(scale: Vec3) -> bool {
    scale.is_finite() && scale.min_element() > 0.0 && scale.max_element() <= JEWELRY_SHINE_MAX_DIM
}

pub fn is_jewelry_shine_point(point_name: &str) -> bool {
    if kind_of(point_name) == Some(Kind::Jewelry) {
        return true;
    }
    let n = point_name.to_ascii_lowercase();
    ["ring finger", "forearm", "stomach", "belly", "hand", "wrist"]
        .iter()
        .any(|part| n.contains(part))
}

/// Settings from the Physics panel, given every frame by the app.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub on: bool,
    pub hair: f32,
    pub jewelry: f32,
    /// Right-click presets by inventory item: 1 hair, 2 jewelry, 0 none.
    pub presets: HashMap<Uuid, u8>,
}

impl Config {
    /// The sway for one attachment point, with the preset of an item
    /// worn there (if any) winning over the point's own kind. The
    /// amount is the matching slider (0 = still).
    pub fn amount(&self, point_name: &str, preset: Option<u8>) -> Option<(Kind, f32)> {
        if !self.on {
            return None;
        }
        let kind = match preset {
            Some(0) => return None,
            Some(1) => Kind::Hair,
            Some(2) => Kind::Jewelry,
            _ => kind_of(point_name)?,
        };
        let amount = match kind {
            Kind::Hair => self.hair,
            Kind::Jewelry => self.jewelry,
        };
        (amount > 0.0).then_some((kind, amount.clamp(0.0, 2.0)))
    }
}

/// The spring: tilt (pitch, roll in radians, wearer frame) and its speed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sway {
    tilt: [f32; 2],
    speed: [f32; 2],
    last_pos: Option<Vec3>,
    last_rot: Quat,
    last_at: Option<Instant>,
}

impl Sway {
    /// Advance with our avatar's place this frame. Returns the tilt to
    /// apply (pitch, roll); both 0 while standing still for a moment.
    pub fn update(&mut self, pos: Vec3, rot: Quat, now: Instant) -> [f32; 2] {
        let dt = self.last_at.map(|t| now.saturating_duration_since(t).as_secs_f32()).unwrap_or(0.0);
        let moved = self.last_pos.map(|p| pos - p).unwrap_or(Vec3::ZERO);
        self.last_pos = Some(pos);
        self.last_rot = rot;
        self.last_at = Some(now);
        // .36 crash guard: a non-finite place/rotation (a bad update
        // mid-teleport) must settle, never poison the tilt with NaN
        // and write NaN anchor matrices for the GPU
        if !(0.0 < dt && dt < 0.5)
            || !pos.is_finite()
            || !rot.is_finite()
            || rot.length_squared() < 0.5
            || !moved.is_finite()
            || moved.length() > 5.0
        {
            // first frame, a pause, or a teleport: settle, no jump
            self.tilt = [0.0, 0.0];
            self.speed = [0.0, 0.0];
            return self.tilt;
        }
        // how fast we move in our own frame (x forward, y left, z up):
        // the sway leans against it, capped so a run stays pretty.
        // .45 (Kela: hair moving like the wind is blowing crazy on
        // login): gentle by default -- a dead zone so standing/idle
        // position jitter never reads as wind, a much smaller lean,
        // and a soft, well-damped spring that settles instead of
        // whipping back and forth.
        let vel = rot.inverse() * (moved / dt);
        let calm = |v: f32| if v.abs() < 0.2 { 0.0 } else { v - 0.2 * v.signum() };
        let target = [
            (calm(vel.x) * 0.02).clamp(-0.06, 0.06),
            (-calm(vel.y) * 0.02).clamp(-0.06, 0.06),
        ];
        // damped spring toward the target (a pendant's lag and settle),
        // substepped so a slow frame cannot make it oscillate
        let (stiff, damp) = (14.0, 6.5);
        let steps = ((dt / (1.0 / 60.0)).ceil() as u32).clamp(1, 12);
        let h = dt / steps as f32;
        for _ in 0..steps {
            for k in 0..2 {
                let accel = (target[k] - self.tilt[k]) * stiff - self.speed[k] * damp;
                self.speed[k] += accel * h;
                self.tilt[k] = (self.tilt[k] + self.speed[k] * h).clamp(-0.09, 0.09);
            }
        }
        if !self.tilt.iter().chain(&self.speed).all(|v| v.is_finite()) {
            self.tilt = [0.0, 0.0];
            self.speed = [0.0, 0.0];
        }
        // .36: snap a settled sway to exactly still, so standing
        // still stops rewriting the own-avatar anchors every frame
        if target == [0.0, 0.0] && self.still() {
            self.tilt = [0.0, 0.0];
            self.speed = [0.0, 0.0];
        }
        self.tilt
    }

    /// The tilt as a rotation in the wearer frame, scaled by a slider.
    pub fn rotation(tilt: [f32; 2], amount: f32) -> Quat {
        if !tilt.iter().all(|v| v.is_finite()) || !amount.is_finite() {
            return Quat::IDENTITY;
        }
        let a = amount.clamp(0.0, 2.0);
        // pitch about y (left), roll about x (forward)
        (Quat::from_rotation_y(tilt[0] * a) * Quat::from_rotation_x(tilt[1] * a)).normalize()
    }

    pub fn still(&self) -> bool {
        self.tilt.iter().chain(&self.speed).all(|v| v.abs() < 0.0005)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn points_classify_and_presets_win() {
        assert_eq!(kind_of("Skull"), Some(Kind::Hair));
        assert_eq!(kind_of("Left Ear"), Some(Kind::Jewelry));
        assert_eq!(kind_of("Chest"), Some(Kind::Jewelry));
        assert_eq!(kind_of("Left Foot"), None);
        let cfg = Config {
            on: true,
            hair: 0.6,
            jewelry: 0.8,
            presets: HashMap::new(),
        };
        assert_eq!(cfg.amount("Skull", None), Some((Kind::Hair, 0.6)));
        assert_eq!(cfg.amount("Skull", Some(2)), Some((Kind::Jewelry, 0.8)));
        assert_eq!(cfg.amount("Skull", Some(0)), None, "preset off stills the point");
        assert_eq!(cfg.amount("Left Foot", Some(1)), Some((Kind::Hair, 0.6)));
        let off = Config { on: false, ..cfg };
        assert_eq!(off.amount("Skull", None), None);
    }

    #[test]
    fn jewelry_shine_points_cover_the_jewelry_places() {
        for name in [
            "Chest",
            "Neck",
            "Left Ear",
            "Alt Right Ear",
            "Nose",
            "Left Ring Finger",
            "Right Ring Finger",
            "R Forearm",
            "L Forearm",
            "Left Hand",
            "Right Hand",
            "Stomach",
        ] {
            assert!(is_jewelry_shine_point(name), "{name} shines");
        }
        for name in [
            "Skull",
            "Left Shoulder",
            "Left Foot",
            "Spine",
            "Pelvis",
            "Mouth",
            "Left Pec",
            "Avatar Center",
            "Center",
            "Top Right",
        ] {
            assert!(!is_jewelry_shine_point(name), "{name} does not shine");
        }
    }

    #[test]
    fn jewelry_shine_size_excludes_bodies_and_tops() {
        assert!(jewelry_shine_size_ok(Vec3::new(0.25, 0.05, 0.30)), "necklace");
        assert!(jewelry_shine_size_ok(Vec3::new(0.04, 0.02, 0.09)), "earring");
        assert!(!jewelry_shine_size_ok(Vec3::new(0.55, 0.35, 0.65)), "top");
        assert!(!jewelry_shine_size_ok(Vec3::new(0.6, 0.4, 1.7)), "body");
        assert!(!jewelry_shine_size_ok(Vec3::new(f32::NAN, 0.1, 0.1)));
        assert!(!jewelry_shine_size_ok(Vec3::ZERO));
    }

    #[test]
    fn walking_leans_then_settles() {
        let start = Instant::now();
        let mut sway = Sway::default();
        let mut pos = Vec3::ZERO;
        assert_eq!(sway.update(pos, Quat::IDENTITY, start), [0.0, 0.0]);
        // walk forward at 3 m/s for a second
        for i in 1..=60 {
            pos.x += 3.0 / 60.0;
            sway.update(pos, Quat::IDENTITY, start + Duration::from_millis(i * 16));
        }
        assert!(sway.tilt[0] > 0.03, "leans gently while walking: {:?}", sway.tilt);
        assert!(sway.tilt[0] < 0.09, ".45: never whips: {:?}", sway.tilt);
        // stand still: it settles back to rest
        for i in 61..=240 {
            sway.update(pos, Quat::IDENTITY, start + Duration::from_millis(i * 16));
        }
        assert!(sway.still(), "settled: {:?}", sway.tilt);
        assert_eq!(sway.tilt, [0.0, 0.0], ".36: settled sway snaps to still");
    }

    #[test]
    fn bad_transform_settles_instead_of_nan() {
        let start = Instant::now();
        let mut sway = Sway::default();
        sway.update(Vec3::ZERO, Quat::IDENTITY, start);
        let tilt = sway.update(Vec3::new(f32::NAN, 0.0, 0.0), Quat::IDENTITY, start + Duration::from_millis(16));
        assert_eq!(tilt, [0.0, 0.0]);
        assert_eq!(Sway::rotation([f32::NAN, 0.0], 1.0), Quat::IDENTITY);
        assert_eq!(Sway::rotation([0.1, 0.0], f32::NAN), Quat::IDENTITY);
    }
}
