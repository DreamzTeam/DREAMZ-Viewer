//! DREAMZ local inventory pictures (IMVU-style preview): a picture Kela
//! assigns to an inventory item or folder, kept on this computer only.
//! Second Life items usually carry no thumbnail, and the grid thumbnail
//! (`inventory_thumbnail`) can only be set on mutable entries and uploads
//! to the grid; a local picture works for any entry, costs nothing, and
//! never leaves the machine. One PNG per entry under the account folder,
//! named by the entry's UUID, at most 256 px on a side. The gallery tile
//! asks for it under a synthetic picture id (`thumbnail::local_picture_id`)
//! so it flows through the same wanted-images path as grid pictures, but
//! it is loaded from disk here instead of fetched from the grid.

use super::*;
use crate::ui::inventory::LocalThumbKind;
use std::collections::HashSet;
use std::path::PathBuf;
use uuid::Uuid;

/// Longest side of a stored local picture: the gallery's largest tile.
const SIDE: u32 = 256;

pub(super) fn dir(agent: &Uuid) -> PathBuf {
    crate::settings::account_dir(agent).join("inventory_thumbnails")
}

pub(super) fn path(agent: &Uuid, item: Uuid) -> PathBuf {
    dir(agent).join(format!("{item}.png"))
}

/// The entries that have a local picture, from the folder's file names.
/// A missing folder is simply none yet.
pub(super) fn list(agent: &Uuid) -> HashSet<Uuid> {
    let mut found = HashSet::new();
    if let Ok(entries) = std::fs::read_dir(dir(agent)) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(stem) = name.to_str().and_then(|n| n.strip_suffix(".png")) else {
                continue;
            };
            if let Ok(item) = Uuid::parse_str(stem) {
                found.insert(item);
            }
        }
    }
    found
}

/// Decode `image`, shrink it to fit `SIDE`, and store it as `item`'s
/// local picture. Returns the stored RGBA pixels (for immediate display).
fn store(agent: &Uuid, item: Uuid, image: &image::RgbaImage) -> Result<(u32, u32, Vec<u8>), String> {
    let (w, h) = image.dimensions();
    let scale = (SIDE as f32 / w.max(1) as f32).min(SIDE as f32 / h.max(1) as f32).min(1.0);
    let resized;
    let image = if scale < 1.0 {
        resized = image::imageops::resize(
            image,
            ((w as f32 * scale) as u32).max(1),
            ((h as f32 * scale) as u32).max(1),
            image::imageops::FilterType::Triangle,
        );
        &resized
    } else {
        image
    };
    let folder = dir(agent);
    std::fs::create_dir_all(&folder).map_err(|e| format!("Could not create the picture folder: {e}"))?;
    image
        .save(path(agent, item))
        .map_err(|e| format!("Could not save the picture: {e}"))?;
    let (w, h) = image.dimensions();
    Ok((w, h, image.as_raw().clone()))
}

/// A finished local-picture job: the entry, and its pixels or why not.
/// `Ok(None)` is a removal.
struct Done {
    item: Uuid,
    result: Result<Option<(u32, u32, Vec<u8>)>, String>,
}

pub(super) struct LocalThumbs {
    tx: crossbeam_channel::Sender<Done>,
    rx: crossbeam_channel::Receiver<Done>,
    /// The account whose folder was listed into the inventory windows.
    loaded_for: Option<Uuid>,
    /// A "capture current look" waiting for a free capture slot, and one
    /// whose frame is being drawn.
    pub capture: Option<Uuid>,
    pub capturing: Option<Uuid>,
}

impl Default for LocalThumbs {
    fn default() -> Self {
        let (tx, rx) = crossbeam_channel::bounded(4);
        Self {
            tx,
            rx,
            loaded_for: None,
            capture: None,
            capturing: None,
        }
    }
}

impl App {
    /// Once per account: tell the inventory windows which entries have a
    /// local picture, so their tiles ask for them.
    pub(super) fn poll_local_thumbnails(&mut self) {
        let agent = self.world.agent_id;
        if !agent.is_nil() && self.local_thumbs.loaded_for != Some(agent) {
            self.local_thumbs.loaded_for = Some(agent);
            let found = list(&agent);
            self.inventory_ui.local_thumbs.clone_from(&found);
            self.dual_inventory_ui.local_thumbs = found;
        }
        while let Ok(done) = self.local_thumbs.rx.try_recv() {
            match done.result {
                Ok(Some((w, h, rgba))) => {
                    let picture = crate::ui::inventory::thumbnail::local_picture_id(done.item);
                    let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                    let texture = self
                        .egui_ctx
                        .load_texture(format!("dreamz-local-{picture}"), ci, egui::TextureOptions::LINEAR);
                    // Not noted in the image cache: it is read from disk,
                    // not fetched again from the grid.
                    self.ui_images.insert(picture, texture);
                    self.inventory_ui.local_thumbs.insert(done.item);
                    self.dual_inventory_ui.local_thumbs.insert(done.item);
                }
                Ok(None) => {
                    let picture = crate::ui::inventory::thumbnail::local_picture_id(done.item);
                    self.ui_images.remove(&picture);
                    self.inventory_ui.local_thumbs.remove(&done.item);
                    self.dual_inventory_ui.local_thumbs.remove(&done.item);
                }
                Err(reason) => self.inventory_ui.message = reason,
            }
        }
    }

    pub(super) fn local_thumbnail_action(&mut self, item: Uuid, kind: LocalThumbKind) {
        let agent = self.world.agent_id;
        if agent.is_nil() {
            return;
        }
        match kind {
            LocalThumbKind::File => {
                let tx = self.local_thumbs.tx.clone();
                std::thread::spawn(move || {
                    let Some(file) = rfd::FileDialog::new()
                        .set_title("Choose a DREAMZ picture for this item")
                        .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "tga", "webp"])
                        .pick_file()
                    else {
                        return; // cancelled: nothing to say
                    };
                    let result = image::open(&file)
                        .map(|image| image.to_rgba8())
                        .map_err(|e| format!("Could not read that picture: {e}"))
                        .and_then(|image| store(&agent, item, &image))
                        .map(Some);
                    let _ = tx.send(Done { item, result });
                });
            }
            LocalThumbKind::Capture => {
                if self.local_thumbs.capture.is_some() || self.local_thumbs.capturing.is_some() {
                    self.inventory_ui.message = "A snapshot is already in progress.".into();
                } else {
                    self.local_thumbs.capture = Some(item);
                }
            }
            LocalThumbKind::Remove => {
                let tx = self.local_thumbs.tx.clone();
                std::thread::spawn(move || {
                    let result = match std::fs::remove_file(path(&agent, item)) {
                        Ok(()) => Ok(None),
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                        Err(e) => Err(format!("Could not remove the picture: {e}")),
                    };
                    let _ = tx.send(Done { item, result });
                });
            }
        }
    }

    /// The frame a "capture current look" asked for: centre-crop it
    /// square, store it as the entry's local picture, show it at once.
    pub(super) fn local_thumbnail_captured(&mut self, w: u32, h: u32, pixels: Vec<u8>) {
        let Some(item) = self.local_thumbs.capturing.take() else {
            return;
        };
        let agent = self.world.agent_id;
        let tx = self.local_thumbs.tx.clone();
        std::thread::spawn(move || {
            let result = image::RgbaImage::from_raw(w, h, pixels)
                .ok_or_else(|| "The snapshot could not be read.".to_owned())
                .and_then(|image| {
                    let side = w.min(h);
                    let cropped = image::imageops::crop_imm(&image, (w - side) / 2, (h - side) / 2, side, side).to_image();
                    store(&agent, item, &cropped)
                })
                .map(Some);
            let _ = tx.send(Done { item, result });
        });
    }

    /// A wanted picture that is a local one: load it from disk into the
    /// interface images. True when `picture` was a local picture id
    /// (loaded or not), so the grid fetch is skipped for it.
    pub(super) fn load_local_thumbnail(&mut self, picture: Uuid) -> bool {
        let Some(item) = self
            .inventory_ui
            .local_thumbs
            .iter()
            .chain(self.dual_inventory_ui.local_thumbs.iter())
            .find(|item| crate::ui::inventory::thumbnail::local_picture_id(**item) == picture)
            .copied()
        else {
            return false;
        };
        if self.ui_images.contains_key(&picture) {
            return true;
        }
        match image::open(path(&self.world.agent_id, item)) {
            Ok(image) => {
                let image = image.to_rgba8();
                let (w, h) = image.dimensions();
                let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], image.as_raw());
                let texture = self
                    .egui_ctx
                    .load_texture(format!("dreamz-local-{picture}"), ci, egui::TextureOptions::LINEAR);
                self.ui_images.insert(picture, texture);
            }
            Err(e) => {
                log::warn!("local inventory picture {item}: {e}");
                // Stop asking every frame for a file that is gone.
                self.inventory_ui.local_thumbs.remove(&item);
                self.dual_inventory_ui.local_thumbs.remove(&item);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_list_remove_round_trip() {
        let agent = Uuid::new_v4();
        // Point the account folder at a temp root via the test hook the
        // settings module already provides for unit tests, when present;
        // otherwise use a unique agent id under the real config folder
        // and clean up after.
        let item = Uuid::new_v4();
        let other = Uuid::new_v4();
        let image = image::RgbaImage::from_pixel(512, 256, image::Rgba([0, 145, 255, 255]));
        let (w, h, rgba) = store(&agent, item, &image).expect("store");
        assert_eq!((w, h), (256, 128), "shrunk to fit, proportions kept");
        assert_eq!(rgba.len(), (w * h * 4) as usize);
        let found = list(&agent);
        assert!(found.contains(&item));
        assert!(!found.contains(&other));
        std::fs::remove_file(path(&agent, item)).expect("remove");
        assert!(!list(&agent).contains(&item));
        let _ = std::fs::remove_dir_all(dir(&agent));
    }
}
