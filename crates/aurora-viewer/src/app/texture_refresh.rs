// Original copyright notices of the code this file ports or follows, from the
// Second Life viewer and Firestorm sources (indra/):
//   newview/llavatarpropertiesprocessor.cpp,
//   newview/llavatarpropertiesprocessor.h, newview/llviewermenu.cpp,
//   newview/llvoavatarself.cpp, newview/llvoavatarself.h
//     Copyright (C) 2010-2014, Linden Research, Inc.
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the Aurora Viewer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! "Refresh textures" and "Force appearance update (rebake)", after
//! Firestorm's Object.TexRefresh / Avatar.TexRefresh and
//! handle_rebake_textures (indra/newview/llviewermenu.cpp, originally LGPL
//! 2.1): the textures are forgotten and downloaded again
//! (`TextureStreamer::refresh`), and for a rebake the server is asked to
//! bake our outfit again (`World::rebake`).

use super::App;
use crate::scene::avatar;
use aurora_net::NetCommand;
use uuid::Uuid;

impl App {
    /// Object.TexRefresh (handle_object_tex_refresh): every texture of the
    /// linkset, those of its faces, of their materials (normal, specular,
    /// glTF maps) and its sculpt map, as the selection a right click makes.
    pub(super) fn refresh_object_textures(&mut self, id: Uuid) {
        let Some(idx) = self.world.objects.index_of_uuid(&id) else {
            return;
        };
        let root = super::context_menu::linkset_root(&self.world, idx);
        let mut ids: Vec<Uuid> = Vec::new();
        for prim in crate::build::family(&self.world, root) {
            for t in self.scene.gpu.get(prim).map_or(&[][..], |g| &g.tex_ids[..]) {
                if !ids.contains(t) {
                    ids.push(*t);
                }
            }
        }
        let asked = ids.iter().filter(|t| self.scene.textures.refresh(t)).count();
        log::info!("refresh textures of object {id}: {asked} textures");
    }

    /// Avatar.TexRefresh (avatar_tex_refresh): its bakes are downloaded
    /// again, and the simulator is asked for its appearance anew
    /// (sendAvatarTexturesRequest).
    pub(super) fn refresh_avatar_textures(&mut self, id: Uuid) -> usize {
        let Some(idx) = self.world.objects.index_of_uuid(&id) else {
            return 0;
        };
        let bakes = avatar::refreshable_bakes(|te| self.world.bake_texture(idx, te));
        let asked = bakes.iter().filter(|t| self.scene.textures.refresh(t)).count();
        log::info!("refresh textures of avatar {id}: {asked} bakes");
        self.send(NetCommand::AvatarTexturesRequest(id));
        asked
    }

    /// DREAMZ .19/.23: the toolbar's easy Refresh textures button
    /// (Kela: blurry skin/tattoos, Refresh not grasping, bad lag).
    /// Sharpens the largest textures on screen (see
    /// `TextureStreamer::refresh_in_view`: no 512-texture
    /// re-download storm, which fed the lag and brought the same
    /// coarse level back), downloads our own bakes again at their
    /// full want, and says in nearby chat how many are sharpening
    /// so she knows the tap landed.
    pub(super) fn refresh_textures_around(&mut self) {
        if !self.in_world() {
            return;
        }
        // .24 lag: 128 textures held at their finest level for
        // 90 s fed video-memory pressure (and the lag with it);
        // the 48 largest on screen -- skin, tattoos and what she
        // is looking at first -- sharpen the same way for less
        let sharpened = self.scene.textures.refresh_in_view(48);
        let me = self.world.agent_id;
        let asked = sharpened + self.refresh_avatar_textures(me);
        log::info!("refresh textures button: {asked} textures on screen");
        self.world
            .system_message(aurora_i18n::tr!("app-refresh-textures-notice", count = asked));
    }

    /// Advanced.RebakeTextures (handle_rebake_textures): the server bakes
    /// our outfit again (`World::rebake`) and our bakes are downloaded again
    /// (FIRE-11800). Its local parts have no counterpart here: Aurora only
    /// knows server bakes (forceBakeAllTextures), and the mesh LOD reset
    /// and the region-crossing flag are not ported.
    pub(super) fn rebake(&mut self) {
        if !self.in_world() {
            return;
        }
        log::info!("rebake: asking the server for a new appearance");
        self.world.rebake();
        for cmd in std::mem::take(&mut self.world.outfit.commands) {
            self.send(cmd);
        }
        let me = self.world.agent_id;
        self.refresh_avatar_textures(me);
    }
}
