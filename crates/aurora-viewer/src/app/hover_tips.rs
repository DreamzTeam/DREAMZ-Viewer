// Original copyright notices of the code this file ports or follows, from the
// Second Life viewer and Firestorm sources (indra/):
//   newview/llselectmgr.cpp, newview/llselectmgr.h,
//   newview/llviewerparcelmgr.cpp, newview/llviewerparcelmgr.h
//     Copyright (C) 2010, Linden Research, Inc.
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the Aurora Viewer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! The world's hover tips each frame (`hover_tips.rs` says what they show
//! and when, `ui/hover_tips.rs` draws them): the subject the hover pick
//! found last frame, the requests its tip needs, the tip drawn and its
//! buttons.

use super::App;
use crate::hover_tips::{self as tips, Subject, TipAction};
use crate::settings::HoverTipForm;
use crate::theme::Palette;
use crate::ui::context::CtxAction;
use glam::Vec3;
use std::time::{Duration, Instant};

/// What the tips keep between frames.
#[derive(Default)]
pub(crate) struct HoverTipsState {
    pub timing: tips::Timing,
    pub parcels: tips::HoverParcels,
    /// Where the tip was drawn last frame (the pointer may rest on it).
    rect: Option<egui::Rect>,
    /// The world point of the shown subject (the land under it, the
    /// distance to an avatar).
    point: Vec3,
    /// The tip drawn last frame (the demo's log, tests).
    pub last: Option<tips::Tip>,
    /// The avatar under the pointer last frame and the point on it (the
    /// hover search leaves avatars out).
    pub avatar: Option<(usize, Vec3)>,
    /// DREAMZ quick-action pill: the object it is for, where it is anchored,
    /// its rect last frame (the pointer may move onto it to click), and
    /// since when the pointer has rested on the object.
    quick: Option<(Subject, Vec3, egui::Pos2, Option<egui::Rect>, Instant)>,
}

/// What the DREAMZ quick pill did this frame.
enum Quick {
    /// A pill button was clicked.
    Action(CtxAction),
    /// The small pill is up for furniture: no big hover bubble beside it.
    FurniturePill,
    /// No pill (or a pill the bubble may still accompany, e.g. a vendor).
    None,
}

impl App {
    /// The tips are on: the saved settings (the main switch, or avatars
    /// alone), or the demo's scenario.
    pub(super) fn hover_tips_on(&self) -> bool {
        tips::any_enabled(&self.settings.hover_tips) || (self.demo && crate::demo::hover_tips::scenario().is_some())
    }

    /// The tips of this frame, from the hover of the last one; the action
    /// of a card's button. Nothing while they are off, in mouselook or over
    /// a held photo (`shown` false).
    pub(super) fn draw_hover_tips(&mut self, ctx: &egui::Context, p: &Palette, shown: bool) -> Option<CtxAction> {
        // AURORA_DEMO_HOVER_TIPS: the scenario's tips, the saved ones kept
        let (mut settings, legacy) = self
            .demo
            .then(crate::demo::hover_tips::scenario)
            .flatten()
            .unwrap_or_else(|| (self.settings.hover_tips.clone(), self.settings.classic_hover_tips));
        // DREAMZ quick actions work even with hover tips off; the card form
        // already carries the same buttons, so no pill beside it
        if shown && settings.quick_actions && !(settings.enabled && !legacy && settings.form == HoverTipForm::Card) {
            match self.draw_quick_actions(ctx, p, &settings) {
                Quick::Action(action) => return Some(action),
                // Kela: hovering furniture showed the small Sit pill AND a
                // huge box saying Touch. The pill is the whole hover for
                // furniture (the corner readout may still show).
                Quick::FurniturePill if legacy || settings.form != HoverTipForm::Readout => {
                    self.hover_tips.timing.hide();
                    self.hover_tips.rect = None;
                    self.hover_tips.last = None;
                    return None;
                }
                _ => {}
            }
        }
        if !tips::any_enabled(&settings) || !shown {
            self.hover_tips.timing.hide();
            self.hover_tips.rect = None;
            self.hover_tips.last = None;
            return None;
        }
        // avatars alone: no parcel asked nor shown, not even the readout's
        // second line
        settings.land &= settings.enabled;
        let now = Instant::now();
        let hovered = match self.hover_tips.avatar {
            Some((idx, at)) => tips::subject_at(&self.world, Some(idx), at).map(|s| (s, at)),
            None => self
                .look_hover
                .and_then(|(idx, point)| tips::subject_at(&self.world, idx, point).map(|s| (s, point))),
        }
        .filter(|(subject, _)| tips::subject_enabled(*subject, &settings))
        // what RLVa leaves no tip: nothing is asked about it either
        .filter(|(subject, point)| tips::rlva_allows(&self.world, *subject, *point));
        let subject = hovered.map(|(s, _)| (s, s.key(&self.hover_tips.parcels)));
        // the parcel under a bare ground point, or under the subject for the
        // readout's second line (setHoverParcel)
        let readout = !legacy && settings.form == HoverTipForm::Readout;
        if settings.land
            && let Some((s, point)) = hovered
            && (matches!(s, Subject::Land { .. }) || readout)
            && let Some(Subject::Land { handle, local, origin }) = tips::subject_at(&self.world, None, point)
            && let Some(cmd) = self.hover_tips.parcels.request(handle, local, origin, now)
        {
            self.send(cmd);
        }
        let interrupted = ctx.input(|i| {
            i.pointer.any_pressed()
                || i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Key { pressed: true, .. } | egui::Event::MouseWheel { .. }))
        });
        // the demo's resting cursor (AURORA_DEMO_HOVER) moves only the
        // world's, egui has no pointer then
        let ppp = ctx.pixels_per_point();
        let pointer = ctx
            .input(|i| i.pointer.latest_pos())
            .or_else(|| self.demo.then(|| egui::pos2(self.cursor_pos.0 / ppp, self.cursor_pos.1 / ppp)));
        let frame = tips::Frame {
            subject,
            pointer,
            interrupted,
            tip_rect: self.hover_tips.rect,
            follows: readout,
            delay: Duration::from_secs_f32(settings.delay),
            now,
        };
        let Some(shown) = self.hover_tips.timing.update(frame) else {
            self.hover_tips.rect = None;
            self.hover_tips.last = None;
            return None;
        };
        if let Some((s, point)) = hovered
            && s.key(&self.hover_tips.parcels) == shown.key
        {
            self.hover_tips.point = point;
        }
        // the subject must still be what it was (a slot freed and reused)
        let alive = match shown.subject {
            Subject::Object { root, root_id, .. } => self.world.objects.get(root).is_some_and(|o| o.full_id == root_id),
            Subject::Avatar { idx, id } => self.world.objects.get(idx).is_some_and(|o| o.full_id == id),
            Subject::Land { .. } => true,
        };
        // a tip already up when a restriction arrives goes with it
        if !alive || !tips::rlva_allows(&self.world, shown.subject, self.hover_tips.point) {
            self.hover_tips.timing.hide();
            self.hover_tips.rect = None;
            self.hover_tips.last = None;
            return None;
        }
        // ObjectPropertiesFamily of the hovered root (LLSelectMgr::setHoverObject)
        // and its land impact for the card (getSelectedLinksetCost)
        let mut land_impact = None;
        if let Subject::Object { root, root_id, .. } = shown.subject
            && let Some(handle) = self.world.objects.get(root).map(|o| o.key.region)
        {
            if let Some(cmd) = self.interactions.tip_request(handle, root_id) {
                self.send(cmd);
            }
            land_impact = self.build.hover_land_impact(handle, root_id);
            self.flush_build();
        }
        let point = self.hover_tips.point;
        let sources = tips::Sources {
            props: &self.interactions.props,
            parcels: &self.hover_tips.parcels,
            land_impact,
            point,
            agent: self.world.agent.position,
        };
        let tip = tips::build(&mut self.world, shown.subject, &sources, &settings);
        // the readout's second line: the parcel the subject stands on
        let land = if readout && settings.land && !matches!(shown.subject, Subject::Land { .. }) {
            tips::subject_at(&self.world, None, point).and_then(|s| tips::build(&mut self.world, s, &sources, &settings))
        } else {
            None
        };
        let drawn = crate::ui::hover_tips::show(ctx, p, tip.as_ref(), land.as_ref(), settings.form, legacy, shown.anchor);
        if self.demo
            && tip.is_some()
            && tip.as_ref().map(|t| &t.title) != self.hover_tips.last.as_ref().map(|t| &t.title)
            && let Some(t) = &tip
        {
            log::info!(
                "demo hover tip: {:?} {:?} owner={:?} sale={:?} rows={:?} flags={:?} actions={:?} land={:?}",
                t.kind,
                t.title,
                t.owner,
                t.sale,
                t.rows,
                t.flags,
                t.actions,
                land.as_ref().map(|l| &l.title),
            );
        }
        self.hover_tips.rect = drawn.as_ref().map(|d| d.rect);
        self.hover_tips.last = tip;
        let action = drawn.and_then(|d| d.action)?;
        // a button used: the tip goes until the pointer leaves it (a press)
        self.hover_tips.timing.hide();
        Some(match action {
            TipAction::Buy(id) => CtxAction::Buy(id),
            TipAction::Pay(id) => CtxAction::Pay(id),
            TipAction::Touch(local_id) | TipAction::Menu(local_id) => CtxAction::Touch(local_id),
            TipAction::Sit(id, point) => self.sit_action(id, point),
            TipAction::Inspect(id) => CtxAction::Inspect(id),
            TipAction::Profile(id) => CtxAction::Profile(id),
            TipAction::Im(id) => CtxAction::Im(id),
            TipAction::PayResident(id) => CtxAction::PayResident(id),
            TipAction::AboutLand(at) => CtxAction::AboutLand(at),
            TipAction::BuyLand(at) => CtxAction::BuyLand(at),
        })
    }

    /// The CtxAction of a quick Sit: the offset a sit at `point` sends.
    fn sit_action(&self, id: uuid::Uuid, point: Vec3) -> CtxAction {
        let offset = self
            .world
            .objects
            .index_of_uuid(&id)
            .and_then(|idx| super::object_actions::object_sit_offset(&self.world, &self.camera, idx, point, None))
            .unwrap_or(Vec3::ZERO);
        CtxAction::Sit { target: id, offset }
    }

    /// DREAMZ quick actions: after a short rest on an interactive object, a
    /// small pill (Buy L$…, Pay, Touch, Sit) by the pointer. One click on
    /// Buy opens the usual confirmation — L$ is never paid automatically —
    /// and a plain click on the object itself still touches its script.
    fn draw_quick_actions(&mut self, ctx: &egui::Context, p: &Palette, settings: &crate::settings::HoverTips) -> Quick {
        let Some(pointer) = ctx.input(|i| i.pointer.latest_pos()) else {
            return Quick::None;
        };
        let now = Instant::now();
        let hovered = self
            .look_hover
            .and_then(|(idx, point)| tips::subject_at(&self.world, idx, point).map(|s| (s, point)))
            .filter(|(s, _)| matches!(s, Subject::Object { .. }))
            .filter(|(s, point)| tips::rlva_allows(&self.world, *s, *point));
        // moving onto the pill itself: keep the object it was drawn for
        let on_pill = self
            .hover_tips
            .quick
            .as_ref()
            .is_some_and(|(_, _, _, rect, _)| rect.is_some_and(|r| r.expand(6.0).contains(pointer)));
        let (subject, point) = match (hovered, on_pill) {
            (Some(h), _) => h,
            (None, true) => {
                let Some((s, point, ..)) = self.hover_tips.quick else {
                    return Quick::None;
                };
                (s, point)
            }
            (None, false) => {
                self.hover_tips.quick = None;
                return Quick::None;
            }
        };
        let key = subject.key(&self.hover_tips.parcels);
        let same = self.hover_tips.quick.is_some_and(|(s, ..)| s.key(&self.hover_tips.parcels) == key);
        if !same {
            self.hover_tips.quick = Some((subject, point, pointer, None, now));
            return Quick::None;
        }
        let Some((_, _, anchor, _, since)) = self.hover_tips.quick else {
            return Quick::None;
        };
        if now.duration_since(since) < Duration::from_millis(120) {
            return Quick::None;
        }
        // the anchor follows the pointer until it moves onto the pill
        let anchor = if on_pill { anchor } else { pointer };
        let Subject::Object { root, root_id, .. } = subject else {
            return Quick::None;
        };
        if self.world.objects.get(root).is_none_or(|o| o.full_id != root_id) {
            self.hover_tips.quick = None;
            return Quick::None;
        }
        if let Some(handle) = self.world.objects.get(root).map(|o| o.key.region)
            && let Some(cmd) = self.interactions.tip_request(handle, root_id)
        {
            self.send(cmd);
        }
        let mut forced = settings.clone();
        forced.enabled = true;
        forced.all_objects = false;
        forced.land = false;
        let sources = tips::Sources {
            props: &self.interactions.props,
            parcels: &self.hover_tips.parcels,
            land_impact: None,
            point,
            agent: self.world.agent.position,
        };
        let Some(tip) = tips::build(&mut self.world, subject, &sources, &forced) else {
            return Quick::None;
        };
        if tip.actions.is_empty() {
            self.hover_tips.quick = Some((subject, point, anchor, None, since));
            return Quick::None;
        }
        let Some(drawn) = crate::ui::hover_tips::quick_pill(ctx, p, &tip, anchor) else {
            return Quick::None;
        };
        self.hover_tips.quick = Some((subject, point, anchor, Some(drawn.rect), since));
        let Some(action) = drawn.action else {
            return if tip.sit_pointed { Quick::FurniturePill } else { Quick::None };
        };
        self.hover_tips.quick = None;
        Quick::Action(match action {
            TipAction::Buy(id) => CtxAction::Buy(id),
            TipAction::Pay(id) => CtxAction::Pay(id),
            TipAction::Touch(local_id) | TipAction::Menu(local_id) => CtxAction::Touch(local_id),
            TipAction::Sit(id, at) => self.sit_action(id, at),
            _ => return Quick::None,
        })
    }

    /// Ctrl+Shift+T (View.ShowHoverTips): the tips on or off, said in the
    /// nearby chat like the other toggles of a shortcut.
    pub(super) fn toggle_hover_tips(&mut self) {
        let tips = &mut self.settings.hover_tips;
        tips.enabled = !tips.enabled;
        self.world.system_message(if tips.enabled {
            aurora_i18n::tr!("app-hover-tips-on")
        } else {
            aurora_i18n::tr!("app-hover-tips-off")
        });
        self.settings.save();
    }

    /// ParcelProperties of the hovered parcel.
    pub(super) fn on_hover_parcel(&mut self, handle: aurora_net::RegionHandle, parcel: std::sync::Arc<aurora_net::ParcelInfo>) {
        self.world.note_seen_parcel(handle, parcel.clone());
        self.hover_tips.parcels.on_parcel(handle, parcel);
    }
}
