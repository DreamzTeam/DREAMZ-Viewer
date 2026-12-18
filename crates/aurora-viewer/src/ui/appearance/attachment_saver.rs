//! DREAMZ Attachment Saver: an honest helper for the 38-attachment limit.
//!
//! The limit is Second Life's (the simulator refuses a 39th attachment);
//! no viewer can raise it. What frees spots is wearing fewer, bigger
//! linksets: several mod/copy items that sit on the same attachment point
//! can be rezzed, linked into one object, taken back and worn as ONE
//! attachment. This panel finds those groups among what is worn now and
//! walks through the combining steps. It never links anything itself and
//! never touches no-mod items, HUDs, or anything without a copy to fall
//! back on.

use super::{items, widgets};
use crate::{theme::Palette, world::World};
use aurora_net::build::perm;
use egui::RichText;
use std::collections::BTreeMap;
use uuid::Uuid;

/// Second Life's attachment limit, set by the simulator.
pub(super) const LIMIT: usize = 38;

/// One worn item as the saver sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Worn {
    pub id: Uuid,
    pub name: String,
    /// Attachment point; 31..=38 are HUD points.
    pub point: u8,
    pub modify: bool,
    pub copy: bool,
}

impl Worn {
    /// Safe to suggest combining: mod (linking needs it), copy (a backup
    /// stays in inventory if the link goes wrong), and not a HUD (HUDs
    /// must stay separate, clickable, screen-space objects).
    fn combinable(&self) -> bool {
        self.modify && self.copy && !(31..=38).contains(&self.point)
    }
}

/// Combinable worn items grouped by attachment point, only groups of two
/// or more (a lone item saves nothing), biggest saving first.
pub(super) fn groups(worn: &[Worn]) -> Vec<(u8, Vec<&Worn>)> {
    let mut by_point: BTreeMap<u8, Vec<&Worn>> = BTreeMap::new();
    for item in worn.iter().filter(|w| w.combinable()) {
        by_point.entry(item.point).or_default().push(item);
    }
    let mut groups: Vec<_> = by_point.into_iter().filter(|(_, g)| g.len() >= 2).collect();
    for (_, group) in &mut groups {
        group.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }
    groups.sort_by_key(|(_, g)| std::cmp::Reverse(g.len()));
    groups
}

/// Attachment spots the groups could free: each group of n worn as one
/// linkset frees n-1.
pub(super) fn saving(groups: &[(u8, Vec<&Worn>)]) -> usize {
    groups.iter().map(|(_, g)| g.len() - 1).sum()
}

fn worn_items(world: &World) -> Vec<Worn> {
    let points = world.worn_attachment_points();
    world
        .worn_attachment_items()
        .iter()
        .filter_map(|id| {
            let item = world.inventory.items.get(id)?;
            (item.asset_type == 6).then(|| Worn {
                id: *id,
                name: item.name.clone(),
                point: points.get(id).copied().unwrap_or(0),
                modify: item.owner_mask & perm::MODIFY != 0,
                copy: item.owner_mask & perm::COPY != 0,
            })
        })
        .collect()
}

fn point_label(world: &World, point: u8) -> String {
    world
        .avatar_lib
        .attach_names
        .get(&point)
        .map(|name| items::point_name(name).to_owned())
        .unwrap_or_else(|| format!("point {point}"))
}

/// The saver section at the top of the Worn tab.
pub(super) fn show(ui: &mut egui::Ui, p: &Palette, world: &World) {
    let worn = worn_items(world);
    let count = world.worn_attachment_items().len();
    let groups = groups(&worn);
    let saving = saving(&groups);
    let title = if saving > 0 {
        format!("💎 Attachment Saver — {count}/{LIMIT} worn, could free {saving}")
    } else {
        format!("💎 Attachment Saver — {count}/{LIMIT} worn")
    };
    widgets::collapsing(ui, p, "attachment_saver", title, count >= LIMIT - 3, |ui| {
        ui.label(
            RichText::new(format!(
                "Second Life caps everyone at {LIMIT} attachments — no viewer can raise that. \
                 But mod/copy items on the same point can be linked into one object and worn \
                 as a single attachment, freeing the rest."
            ))
            .size(12.0)
            .color(p.muted),
        );
        if groups.is_empty() {
            ui.label(
                RichText::new(
                    "Nothing safe to combine right now: this only suggests worn items that are \
                     both mod and copy, share an attachment point, and are not HUDs. No-mod \
                     items can never be linked by you.",
                )
                .size(12.0)
                .color(p.muted),
            );
            return;
        }
        for (point, group) in &groups {
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "On {} — {} items could wear as 1 (frees {})",
                    point_label(world, *point),
                    group.len(),
                    group.len() - 1
                ))
                .size(12.5)
                .strong()
                .color(p.ink),
            );
            for item in group {
                ui.label(RichText::new(format!("• {}", item.name)).size(12.0).color(p.muted));
            }
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "How to combine a group: 1) In a sandbox or build area, rez a COPY of each item \
                 on the ground (keep the originals as your backup). 2) Shift-click each rezzed \
                 piece to select them all, then Ctrl+L to link — the last piece you click \
                 becomes the root, so click a plain, unscripted piece last. 3) Rename the \
                 linked object, take it into inventory, wear it, and detach the separate \
                 pieces. 4) Check it looks and moves right before deleting anything.",
            )
            .size(12.0)
            .color(p.muted),
        );
        ui.label(
            RichText::new(
                "Careful: skip scripted items (dance/AO/resize scripts can break when linked), \
                 rigged mesh can behave oddly in a linkset, and HUDs should never be linked. \
                 If anything looks wrong, detach the linkset and re-wear your backup copies — \
                 nothing is lost.",
            )
            .size(12.0)
            .color(p.warn),
        );
    });
    ui.add_space(6.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worn(name: &str, point: u8, modify: bool, copy: bool) -> Worn {
        Worn {
            id: Uuid::new_v4(),
            name: name.into(),
            point,
            modify,
            copy,
        }
    }

    #[test]
    fn only_mod_copy_non_hud_groups_on_one_point_are_suggested() {
        let items = vec![
            worn("ring a", 14, true, true),
            worn("ring b", 14, true, true),
            worn("bracelet", 14, true, true),
            worn("no-mod necklace", 14, false, true),
            worn("no-copy earring", 14, true, false),
            worn("dance HUD", 35, true, true),
            worn("other HUD", 35, true, true),
            worn("lone hat", 2, true, true),
        ];
        let groups = groups(&items);
        assert_eq!(groups.len(), 1, "only the mod/copy ring group qualifies");
        assert_eq!(groups[0].0, 14);
        assert_eq!(groups[0].1.len(), 3);
        assert_eq!(saving(&groups), 2, "3 worn as 1 frees 2 of the 38");
    }

    #[test]
    fn nothing_combinable_saves_nothing() {
        let items = vec![worn("body", 1, false, true), worn("head", 2, false, true)];
        assert!(groups(&items).is_empty());
        assert_eq!(saving(&groups(&items)), 0);
    }
}
