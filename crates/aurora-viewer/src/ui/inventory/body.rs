//! DREAMZ Closet body-size labels: which mesh body an outfit or item is
//! made for, read from the names creators already put on folders and
//! items ("Dress [Reborn]", "Top - Legacy Female", "Kupra fit"). Every
//! size of an outfit borrows the same vendor picture, so without this
//! the tiles all look alike and nothing says which body a piece fits.

use crate::world::inventory::{FetchState, Inventory};
use uuid::Uuid;

/// The bodies recognised, in badge/filter order: the label shown, and
/// the name words that mean it. Long words also match glued inside a
/// word ("legacyfemale"); short ones must stand alone ("lara", not
/// "lararium").
const BODIES: &[(&str, &[&str])] = &[
    ("Reborn", &["reborn", "ebody"]),
    ("Legacy", &["legacy"]),
    ("Legacy Perky", &["perky"]),
    ("Maitreya", &["maitreya"]),
    ("Lara X", &["larax"]),
    ("Lara", &["lara"]),
    ("Kupra", &["kupra"]),
    ("Belleza", &["belleza", "freya", "isis", "venus"]),
    ("Gen X", &["genx"]),
    ("Slink", &["slink", "hourglass", "physique"]),
    ("Signature", &["signature", "gianni", "geralt"]),
    ("Kalhene", &["kalhene", "erika"]),
    ("EvoX", &["evox"]),
    ("Lelutka", &["lelutka"]),
    ("Catwa", &["catwa"]),
    ("Genus", &["genus"]),
    ("Kemono", &["kemono"]),
    ("Aesthetic", &["aesthetic", "niramyth"]),
    ("Tonic", &["tonic"]),
    ("LucyBody", &["lucybody"]),
];

/// Every body label a name mentions, in [`BODIES`] order.
pub(super) fn labels_in(name: &str) -> Vec<&'static str> {
    // Split camelCase too ("RebornFit" -> "reborn fit"), then words.
    let mut spaced = String::with_capacity(name.len() + 8);
    let mut prev_lower = false;
    for ch in name.chars() {
        if ch.is_uppercase() && prev_lower {
            spaced.push(' ');
        }
        prev_lower = ch.is_lowercase() || ch.is_numeric();
        spaced.push(ch);
    }
    let lower = spaced.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let joined: String = words.concat();
    let has = |alias: &str| words.iter().any(|w| *w == alias) || (alias.len() >= 5 && joined.contains(alias));
    let mut out: Vec<&'static str> = Vec::new();
    for (label, aliases) in BODIES {
        if aliases.iter().any(|a| has(a)) {
            out.push(label);
        }
    }
    // "Lara X" written as two words, and a Perky piece is a Legacy size:
    // keep the specific label, drop the general one it implies.
    if words.windows(2).any(|w| w == ["lara", "x"]) && !out.contains(&"Lara X") {
        out.retain(|l| *l != "Lara");
        let at = BODIES.iter().position(|(l, _)| *l == "Lara X").unwrap_or(out.len());
        out.insert(at.min(out.len()), "Lara X");
    }
    if out.contains(&"Lara X") {
        out.retain(|l| *l != "Lara");
    }
    if out.contains(&"Legacy Perky") {
        out.retain(|l| *l != "Legacy");
    }
    out
}

/// The bodies an entry is for: its own name; a folder also the names
/// directly inside it (the sizes an outfit folder holds), an item also
/// its folder's name when that names exactly one body (a "Reborn"
/// subfolder's pieces need not repeat it).
pub(super) fn entry_labels(inv: &Inventory, id: Uuid) -> Vec<&'static str> {
    fn add(out: &mut Vec<&'static str>, labels: Vec<&'static str>) {
        for label in labels {
            if !out.contains(&label) {
                out.push(label);
            }
        }
    }
    let mut out: Vec<&'static str> = Vec::new();
    if let Some(folder) = inv.folders.get(&id) {
        add(&mut out, labels_in(&folder.info.name));
        for child in folder.children.iter().chain(&folder.items).take(256) {
            if let Some(f) = inv.folders.get(child) {
                add(&mut out, labels_in(&f.info.name));
            } else if let Some(it) = inv.items.get(child) {
                add(&mut out, labels_in(&it.name));
            }
        }
    } else if let Some(it) = inv.items.get(&id) {
        add(&mut out, labels_in(&it.name));
        if out.is_empty()
            && let Some(parent) = inv.folders.get(&it.parent)
        {
            let inherited = labels_in(&parent.info.name);
            if inherited.len() == 1 {
                add(&mut out, inherited);
            }
        }
    }
    out.sort_by_key(|label| BODIES.iter().position(|(l, _)| l == label).unwrap_or(usize::MAX));
    out
}

/// Whether the Closet body filter keeps `id`: no filter, a matching
/// body, or a folder not fetched yet whose contents are still unknown
/// (hiding it would lose outfits before their sizes are known).
pub(super) fn kept(inv: &Inventory, id: Uuid, body: Option<&str>) -> bool {
    let Some(body) = body else { return true };
    if entry_labels(inv, id).contains(&body) {
        return true;
    }
    inv.folders.get(&id).is_some_and(|f| f.state != FetchState::Fetched)
}

/// The badge text for a tile: up to two bodies, then "+n".
pub(super) fn badge(labels: &[&'static str]) -> Option<String> {
    match labels {
        [] => None,
        [one] => Some((*one).to_owned()),
        [a, b] => Some(format!("{a} · {b}")),
        [a, b, rest @ ..] => Some(format!("{a} · {b} +{}", rest.len())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_names_are_read_from_creator_names() {
        assert_eq!(labels_in("Dress [Reborn]"), ["Reborn"]);
        assert_eq!(labels_in("Top - Legacy Female"), ["Legacy"]);
        assert_eq!(labels_in("eBody Reborn fit"), ["Reborn"]);
        assert_eq!(labels_in("Skirt (Kupra)"), ["Kupra"]);
        assert_eq!(labels_in("Maitreya Lara X"), ["Maitreya", "Lara X"]);
        assert_eq!(labels_in("LaraX jeans"), ["Lara X"]);
        assert_eq!(labels_in("LegacyPerky top"), ["Legacy Perky"]);
        assert_eq!(labels_in("RebornFit dress"), ["Reborn"]);
        assert_eq!(labels_in("Fatpack: Reborn / Legacy / Kupra"), ["Reborn", "Legacy", "Kupra"]);
        assert_eq!(labels_in("Gen.X Curvy"), ["Gen X"]);
        assert!(labels_in("Blue roses tattoo").is_empty());
        assert!(labels_in("Clarabelle dress").is_empty());
    }

    #[test]
    fn badge_caps_at_two_bodies() {
        assert_eq!(badge(&[]), None);
        assert_eq!(badge(&["Reborn"]).as_deref(), Some("Reborn"));
        assert_eq!(badge(&["Reborn", "Legacy", "Kupra"]).as_deref(), Some("Reborn · Legacy +1"));
    }
}
