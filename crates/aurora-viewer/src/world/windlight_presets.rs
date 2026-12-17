// Original copyright notices of the code this file ports or follows, from the
// Second Life viewer and Firestorm sources (indra/):
//   newview/llsettingsvo.cpp
//     Copyright (C) 2017, Linden Research, Inc.
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the Aurora Viewer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! Firestorm's Windlight presets (`indra/newview/app_settings/windlight`:
//! `days`, `skies`, `water`), built into the executable as one deflated
//! archive (`assets/windlight/windlight.zip`, the XML files unchanged, their
//! escaped file names kept). The Windlight day import reads its skies and
//! water from them when the folders beside the imported day are missing, as
//! LLSettingsVODay::buildFromLegacyPreset falls back on LL_PATH_APP_SETTINGS
//! (newview/llsettingsvo.cpp, originally LGPL 2.1; the presets' origin and
//! licence are in NOTICE.md).

use super::env_day_edit::LegacyFolder;
use super::env_select::SettingsKind;
use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, OnceLock};
use uuid::Uuid;

static ARCHIVE: &[u8] = include_bytes!("../../assets/windlight/windlight.zip");

fn folder_name(folder: LegacyFolder) -> &'static str {
    match folder {
        LegacyFolder::Skies => "skies",
        LegacyFolder::Water => "water",
    }
}

/// A built-in preset file of `folder` by its file name (`Default.xml`,
/// `A%2D12AM.xml`…).
pub fn file(folder: LegacyFolder, file_name: &str) -> Option<Vec<u8>> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(ARCHIVE))
        .map_err(|e| log::warn!("built-in windlight presets: {e}"))
        .ok()?;
    let mut entry = zip.by_name(&format!("{}/{file_name}", folder_name(folder))).ok()?;
    let mut data = Vec::with_capacity(entry.size() as usize);
    entry
        .read_to_end(&mut data)
        .map_err(|e| log::warn!("built-in windlight preset {file_name}: {e}"))
        .ok()?;
    Some(data)
}

/// The path a built-in preset is reported under (Firestorm's own).
pub fn shown_path(folder: LegacyFolder, file_name: &str) -> String {
    format!("app_settings/windlight/{}/{file_name}", folder_name(folder))
}

// DREAMZ (.18, Kela's request): every Firestorm Windlight preset in the
// archive is listed in the Environment selector's sky / water / day
// lists (they were built in but only used as a fallback when importing
// a day, so she could not pick them), beside Aurora's time-of-day
// presets and DREAMZ's own realistic skies below. A built-in carries a
// stable synthetic id (never a grid asset): picking it applies the
// converted settings locally, exactly like an inventory settings item,
// and the id saved for the next session resolves from the archive
// again instead of being fetched.

/// DREAMZ's own skies, beside Firestorm's: realistic light for photos
/// and everyday wear, made from the built-in sky (no grid asset).
pub const DREAMZ_SKIES: [&str; 4] = [
    "DREAMZ Realistic Midday",
    "DREAMZ Golden Hour",
    "DREAMZ Blue Hour",
    "DREAMZ Midnight Diamond",
];

fn kind_folder(kind: SettingsKind) -> &'static str {
    match kind {
        SettingsKind::Sky => "skies",
        SettingsKind::Water => "water",
        SettingsKind::Day => "days",
    }
}

/// Every built-in preset name of `kind`, A-Z: Firestorm's whole
/// Windlight set, plus DREAMZ's own skies. Read once from the archive.
pub fn names(kind: SettingsKind) -> &'static [String] {
    static SKIES: OnceLock<Vec<String>> = OnceLock::new();
    static WATERS: OnceLock<Vec<String>> = OnceLock::new();
    static DAYS: OnceLock<Vec<String>> = OnceLock::new();
    let cell = match kind {
        SettingsKind::Sky => &SKIES,
        SettingsKind::Water => &WATERS,
        SettingsKind::Day => &DAYS,
    };
    cell.get_or_init(|| {
        let mut out: Vec<String> = Vec::new();
        if let Ok(zip) = zip::ZipArchive::new(std::io::Cursor::new(ARCHIVE)) {
            let prefix = format!("{}/", kind_folder(kind));
            for entry in zip.file_names() {
                let Ok(entry) = entry else { continue };
                if let Some(rest) = entry.strip_prefix(prefix.as_str())
                    && let Some(stem) = rest.strip_suffix(".xml")
                    && !stem.contains('/')
                {
                    out.push(super::env_edit::legacy_preset_name(stem));
                }
            }
        }
        if kind == SettingsKind::Sky {
            out.extend(DREAMZ_SKIES.iter().map(|n| (*n).to_owned()));
        }
        out.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)));
        out.dedup();
        out
    })
}

/// The stable synthetic id of a built-in preset (FNV-1a over kind and
/// name, twice with different seeds; version/variant bits set so it
/// never reads as a grid asset id).
pub fn builtin_id(kind: SettingsKind, name: &str) -> Uuid {
    let hash = |seed: u64| {
        let mut h = seed;
        for b in [kind as u8].into_iter().chain(name.bytes()) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    };
    let mut v = (u128::from(hash(0xcbf2_9ce4_8422_2325)) << 64) | u128::from(hash(0x8422_2325_cbf2_9ce4));
    v = (v & !(0xf_u128 << 76)) | (0x8_u128 << 76); // version 8 (custom)
    v = (v & !(0x3_u128 << 62)) | (0x2_u128 << 62); // variant 10xx
    Uuid::from_u128(v)
}

/// The built-in preset an id names, if it is one.
pub fn lookup(id: Uuid) -> Option<(SettingsKind, &'static str)> {
    static INDEX: OnceLock<HashMap<Uuid, (SettingsKind, &'static str)>> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            let mut map = HashMap::new();
            for kind in [SettingsKind::Sky, SettingsKind::Water, SettingsKind::Day] {
                for name in names(kind) {
                    map.insert(builtin_id(kind, name), (kind, name.as_str()));
                }
            }
            map
        })
        .get(&id)
        .copied()
}

/// A DREAMZ sky of [`DREAMZ_SKIES`] as rendered: the built-in sky with
/// the hour's sun and a realistic grade (soft haze, natural ambient,
/// gentle gamma), so skin and materials read true.
fn dreamz_sky(name: &str) -> Option<super::eep::SkyFrame> {
    use glam::Vec3;
    let mut sky = match name {
        "DREAMZ Realistic Midday" => super::eep::SkyFrame::with_sun(Vec3::new(0.35, 0.25, 0.9)),
        "DREAMZ Golden Hour" => super::eep::SkyFrame::with_sun(Vec3::new(-0.92, -0.18, 0.22)),
        "DREAMZ Blue Hour" => super::eep::SkyFrame::with_sun(Vec3::new(-0.95, 0.1, -0.06)),
        "DREAMZ Midnight Diamond" => super::eep::SkyFrame::with_sun(Vec3::new(-0.2, 0.3, -0.93)),
        _ => return None,
    };
    match name {
        "DREAMZ Realistic Midday" => {
            sky.sunlight = Vec3::new(0.92, 0.95, 1.0);
            sky.ambient = Vec3::new(0.32, 0.35, 0.42);
            sky.blue_horizon = Vec3::new(0.55, 0.65, 0.85);
            sky.haze_density = 0.35;
            sky.haze_horizon = 0.12;
            sky.cloud_shadow = 0.35;
            sky.gamma = 1.0;
            sky.probe_ambiance = 1.0;
            sky.can_auto_adjust = false;
        }
        "DREAMZ Golden Hour" => {
            sky.sunlight = Vec3::new(1.0, 0.62, 0.38);
            sky.ambient = Vec3::new(0.38, 0.3, 0.34);
            sky.blue_horizon = Vec3::new(0.85, 0.55, 0.42);
            sky.blue_density = Vec3::new(0.35, 0.32, 0.55);
            sky.haze_density = 0.55;
            sky.haze_horizon = 0.25;
            sky.cloud_color = Vec3::new(0.95, 0.7, 0.6);
            sky.gamma = 1.05;
            sky.probe_ambiance = 1.0;
            sky.can_auto_adjust = false;
        }
        "DREAMZ Blue Hour" => {
            sky.sunlight = Vec3::new(0.45, 0.55, 0.85);
            sky.ambient = Vec3::new(0.22, 0.28, 0.45);
            sky.blue_horizon = Vec3::new(0.3, 0.42, 0.75);
            sky.blue_density = Vec3::new(0.16, 0.28, 0.62);
            sky.haze_density = 0.5;
            sky.star_brightness = 350.0;
            sky.gamma = 1.0;
            sky.probe_ambiance = 1.0;
            sky.can_auto_adjust = false;
        }
        _ => {
            sky.sunlight = Vec3::new(0.25, 0.32, 0.55);
            sky.ambient = Vec3::new(0.14, 0.18, 0.32);
            sky.blue_horizon = Vec3::new(0.12, 0.2, 0.45);
            sky.blue_density = Vec3::new(0.08, 0.16, 0.42);
            sky.haze_density = 0.4;
            sky.star_brightness = 600.0;
            sky.moon_brightness = 0.9;
            sky.gamma = 1.0;
            sky.probe_ambiance = 1.0;
            sky.can_auto_adjust = false;
        }
    }
    Some(sky)
}

/// The settings of a built-in preset id, converted from the archive
/// (a day brings its skies and the default water, as Firestorm's day
/// import does); None when the id is not a built-in or cannot convert.
pub fn settings_for(id: Uuid) -> Option<Arc<super::eep::Settings>> {
    let (kind, name) = lookup(id)?;
    let settings = match kind {
        SettingsKind::Sky => {
            if let Some(sky) = dreamz_sky(name) {
                super::eep::Settings::Sky(sky)
            } else {
                let data = super::env_day_edit::legacy_file_names(name)
                    .iter()
                    .find_map(|n| file(LegacyFolder::Skies, n))?;
                let doc = super::env_edit::SettingsDoc::import_legacy_sky(&data, name)?;
                super::eep::Settings::Sky(doc.sky())
            }
        }
        SettingsKind::Water => {
            let data = super::env_day_edit::legacy_file_names(name)
                .iter()
                .find_map(|n| file(LegacyFolder::Water, n))?;
            let doc = super::env_edit::SettingsDoc::import_legacy_water(&data, name)?;
            super::eep::Settings::Water(doc.water())
        }
        SettingsKind::Day => {
            let data = super::env_day_edit::legacy_file_names(name).iter().find_map(|n| {
                let mut zip = zip::ZipArchive::new(std::io::Cursor::new(ARCHIVE)).ok()?;
                let mut entry = zip.by_name(&format!("days/{n}")).ok()?;
                let mut bytes = Vec::with_capacity(entry.size() as usize);
                entry.read_to_end(&mut bytes).ok()?;
                Some(bytes)
            })?;
            let mut read = |folder: LegacyFolder, preset: &str| {
                super::env_day_edit::legacy_file_names(preset)
                    .iter()
                    .find_map(|n| file(folder, n).map(|d| (d, shown_path(folder, n))))
                    .ok_or_else(|| preset.to_owned())
            };
            let doc = super::env_day_edit::DayDoc::import_legacy(&data, &format!("days/{name}.xml"), name, &mut read).ok()?;
            super::eep::Settings::Day(doc.day())
        }
    };
    Some(Arc::new(settings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::env_day_edit::{DayDoc, legacy_file_names};

    #[test]
    fn firestorm_presets_are_built_in() {
        let water = file(LegacyFolder::Water, "Default.xml").expect("the default water");
        assert!(crate::world::env_edit::SettingsDoc::import_legacy_water(&water, "Default").is_some());
        // a sky named with a dash is found under its escaped file name
        let names = legacy_file_names("A-12AM");
        assert!(names.iter().any(|n| file(LegacyFolder::Skies, n).is_some()));
        assert!(file(LegacyFolder::Skies, "No such sky.xml").is_none());
        // a whole day of Firestorm's: its skies and the default water
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(ARCHIVE)).expect("archive");
        let mut day = Vec::new();
        zip.by_name("days/Default.xml")
            .expect("the default day")
            .read_to_end(&mut day)
            .expect("read");
        let mut read = |folder: LegacyFolder, preset: &str| {
            legacy_file_names(preset)
                .iter()
                .find_map(|n| file(folder, n).map(|d| (d, shown_path(folder, n))))
                .ok_or_else(|| preset.to_owned())
        };
        let d = DayDoc::import_legacy(&day, "days/Default.xml", "Default", &mut read).expect("imported");
        assert!(d.tracks[1].len() >= 4);
    }

    #[test]
    fn every_firestorm_windlight_is_listed_and_applies() {
        // the whole archive: 768 skies + DREAMZ's own, 58 waters, 18 days
        assert_eq!(names(SettingsKind::Sky).len(), 768 + DREAMZ_SKIES.len());
        assert_eq!(names(SettingsKind::Water).len(), 58);
        assert_eq!(names(SettingsKind::Day).len(), 18);
        for name in DREAMZ_SKIES {
            assert!(names(SettingsKind::Sky).iter().any(|n| n == name), "{name} listed");
        }
        // ids are stable, unique per kind, and resolve back
        let mut seen = std::collections::HashSet::new();
        for kind in [SettingsKind::Sky, SettingsKind::Water, SettingsKind::Day] {
            for name in names(kind) {
                let id = builtin_id(kind, name);
                assert!(seen.insert(id), "unique id for {name}");
                assert_eq!(lookup(id), Some((kind, name.as_str())));
            }
        }
        // a Firestorm sky, water and day convert and apply; a DREAMZ sky too
        for (kind, name) in [
            (SettingsKind::Sky, "A-12AM"),
            (SettingsKind::Water, "Default"),
            (SettingsKind::Day, "Default"),
            (SettingsKind::Sky, "DREAMZ Golden Hour"),
        ] {
            let id = builtin_id(kind, name);
            assert!(settings_for(id).is_some(), "{name} converts");
        }
        assert!(settings_for(Uuid::nil()).is_none());
    }
}
