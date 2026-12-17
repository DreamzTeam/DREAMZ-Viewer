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
    ("Reborn", &["reborn", "ebody", "waifus", "waifu"]),
    ("Legacy", &["legacy"]),
    ("Legacy Perky", &["perky"]),
    ("Legacy Athletic", &["legacyathletic"]),
    ("Maitreya", &["maitreya"]),
    ("Lara X", &["larax"]),
    ("Lara", &["lara"]),
    ("Petite", &["petite"]),
    ("Kupra", &["kupra", "kups", "inithium"]),
    ("Belleza", &["belleza", "freya", "isis", "venus"]),
    ("Gen X", &["genx"]),
    ("Gen X Curvy", &["genxcurvy"]),
    ("Gen X Classic", &["genxclassic"]),
    ("Slink", &["slink"]),
    ("Hourglass", &["hourglass"]),
    ("Physique", &["physique"]),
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
    ("Prima", &["prima"]),
    ("Anatomy", &["anatomy"]),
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
    // Shape variants written as separate words: the specific shape
    // replaces the general body it belongs to, so the chip under the
    // picture says the shape she actually has to pick.
    let pair = |a: &str, b: &str| words.windows(2).any(|w| w == [a, b]) || joined.contains(&format!("{a}{b}"));
    let shape = |out: &mut Vec<&'static str>, label: &'static str, general: &str| {
        if !out.contains(&label) {
            out.push(label);
        }
        out.retain(|l| *l != general);
    };
    if pair("legacy", "athletic") {
        shape(&mut out, "Legacy Athletic", "Legacy");
    }
    if pair("gen", "x") && !out.contains(&"Gen X") {
        out.push("Gen X");
    }
    if out.contains(&"Gen X") && words.contains(&"curvy") {
        shape(&mut out, "Gen X Curvy", "Gen X");
    }
    if out.contains(&"Gen X") && words.contains(&"classic") {
        shape(&mut out, "Gen X Classic", "Gen X");
    }
    out.sort_by_key(|label| BODIES.iter().position(|(l, _)| l == label).unwrap_or(usize::MAX));
    out
}

fn add_labels(out: &mut Vec<&'static str>, labels: Vec<&'static str>) {
    for label in labels {
        if !out.contains(&label) {
            out.push(label);
        }
    }
}

fn sort_labels(out: &mut [&'static str]) {
    out.sort_by_key(|label| BODIES.iter().position(|(l, _)| l == label).unwrap_or(usize::MAX));
}

/// The bodies an entry is for: its own name (and an item's
/// description, where creators often list the fits); a folder also
/// every name inside it a few levels deep -- outfit > colour > size
/// folders, outfit > size items -- because the sizes are rarely all
/// direct children, and a folder not fetched yet still badges from
/// its own name alone. An item also inherits from the nearest
/// ancestor folder naming exactly one body (a "Reborn" subfolder's
/// pieces need not repeat it).
pub(super) fn entry_labels(inv: &Inventory, id: Uuid) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if inv.folders.contains_key(&id) {
        // Bounded walk: a fatpack of thousands must not cost a tile
        // more than reading a thousand names.
        let mut stack: Vec<(Uuid, usize)> = vec![(id, 0)];
        let mut budget = 1024usize;
        while let Some((folder_id, depth)) = stack.pop() {
            let Some(folder) = inv.folders.get(&folder_id) else { continue };
            add_labels(&mut out, labels_in(&folder.info.name));
            for item_id in &folder.items {
                if budget == 0 {
                    break;
                }
                budget -= 1;
                if let Some(it) = inv.items.get(item_id) {
                    add_labels(&mut out, labels_in(&it.name));
                    if !it.desc.is_empty() {
                        add_labels(&mut out, labels_in(&it.desc));
                    }
                }
            }
            if depth < 3 {
                for child in &folder.children {
                    if budget == 0 {
                        break;
                    }
                    budget -= 1;
                    stack.push((*child, depth + 1));
                }
            }
            if budget == 0 {
                break;
            }
        }
    } else if let Some(it) = inv.items.get(&id) {
        add_labels(&mut out, labels_in(&it.name));
        if out.is_empty() && !it.desc.is_empty() {
            add_labels(&mut out, labels_in(&it.desc));
        }
        if out.is_empty() {
            let mut parent = it.parent;
            for _ in 0..3 {
                let Some(folder) = inv.folders.get(&parent) else { break };
                let inherited = labels_in(&folder.info.name);
                if inherited.len() == 1 {
                    add_labels(&mut out, inherited);
                    break;
                }
                parent = folder.info.parent;
            }
        }
    }
    sort_labels(&mut out);
    out
}

/// The size chips under a tile's picture: every body/shape the entry
/// holds, each with the size folder to open when one exists (a
/// "Reborn" subfolder, however deep the colour folders bury it).
/// `None` means the size is pieces in this folder itself: opening
/// the folder with that body filter picked shows them.
pub(super) fn size_entries(inv: &Inventory, id: Uuid) -> Vec<(&'static str, Option<Uuid>)> {
    let mut out: Vec<(&'static str, Option<Uuid>)> = Vec::new();
    let mut put = |label: &'static str, target: Option<Uuid>, out: &mut Vec<(&'static str, Option<Uuid>)>| match out
        .iter_mut()
        .find(|(l, _)| *l == label)
    {
        Some((_, existing)) => {
            if existing.is_none() {
                *existing = target;
            }
        }
        None => out.push((label, target)),
    };
    if inv.folders.contains_key(&id) {
        let mut stack: Vec<(Uuid, usize)> = vec![(id, 0)];
        let mut budget = 1024usize;
        while let Some((folder_id, depth)) = stack.pop() {
            let Some(folder) = inv.folders.get(&folder_id) else { continue };
            // The outfit folder's own name is a label, not a size
            // folder to open; a subfolder naming a body is.
            let target = (folder_id != id).then_some(folder_id);
            for label in labels_in(&folder.info.name) {
                put(label, target, &mut out);
            }
            for item_id in &folder.items {
                if budget == 0 {
                    break;
                }
                budget -= 1;
                if let Some(it) = inv.items.get(item_id) {
                    for label in labels_in(&it.name) {
                        put(label, None, &mut out);
                    }
                    if !it.desc.is_empty() {
                        for label in labels_in(&it.desc) {
                            put(label, None, &mut out);
                        }
                    }
                }
            }
            if depth < 3 {
                for child in &folder.children {
                    if budget == 0 {
                        break;
                    }
                    budget -= 1;
                    stack.push((*child, depth + 1));
                }
            }
            if budget == 0 {
                break;
            }
        }
    } else {
        for label in entry_labels(inv, id) {
            put(label, None, &mut out);
        }
    }
    out.sort_by_key(|(label, _)| BODIES.iter().position(|(l, _)| l == label).unwrap_or(usize::MAX));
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
        assert_eq!(labels_in("Gen.X Curvy"), ["Gen X Curvy"]);
        assert_eq!(labels_in("Gen X Classic fit"), ["Gen X Classic"]);
        assert_eq!(labels_in("Legacy Athletic shirt"), ["Legacy Athletic"]);
        assert_eq!(labels_in("Dress [Kups]"), ["Kupra"]);
        assert_eq!(labels_in("Top for Hourglass"), ["Hourglass"]);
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
