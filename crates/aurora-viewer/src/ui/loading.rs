// Original copyright notices of the code this file ports or follows, from the
// Second Life viewer and Firestorm sources (indra/):
//   newview/llprogressview.cpp, newview/llprogressview.h
//     Copyright (C) 2010, Linden Research, Inc.
//     originally LGPL 2.1 only
//   newview/rlvactions.cpp, newview/rlvactions.h, newview/rlvcommon.cpp,
//   newview/rlvcommon.h, newview/rlvdefines.h
//     Copyright (c) 2009-2020, Kitty Barnett
//     originally LGPL 2.1
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the Aurora Viewer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! Loading (after login) and teleport screens: the DREAMZ presentation.
//! The luxury logo-style backdrop art (or the last view blurred, when that setting is
//! on) stays visible behind a glass card at the top naming the place
//! being loaded (the last location on login, the destination on a
//! teleport) with what is known of it (classification, arrival point,
//! residents, its world map tile), a smaller centred round butterfly
//! logo with a breathing glow, twinkling diamond sparkles and fluttering
//! butterflies, the script wordmark, and — where Aurora put its line of
//! light along the bottom — a wide bottom strip whose row of diamond
//! gems lights up as loading fills. No Aurora line of light. Animation
//! is capped at ~20 fps and freezes to a still, lit frame under Reduce
//! animations, so load-in stays fast.

use crate::theme::Palette;
use aurora_i18n::UiUpper;
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Pos2, Rect, Shape, Vec2};

pub struct LoadingInfo<'a> {
    pub stage: &'a str,
    pub fraction: f32,
    pub region: &'a str,
    pub objects: usize,
    pub textures: (usize, usize),
    pub terrain: f32,
    pub elapsed: f32,
}

/// What is known of the place being loaded, beyond its name.
#[derive(Default)]
pub struct Place<'a> {
    /// Classification label (`bars::maturity_name`), empty when unknown.
    pub maturity: &'a str,
    /// Arrival point "x, y, z", empty when unknown.
    pub position: &'a str,
    /// Residents in the region.
    pub residents: Option<usize>,
    /// World map tile of the region.
    pub tile: Option<&'a egui::TextureHandle>,
    /// Arrival point on the tile, 0..1 from its south-west corner.
    pub pin: Option<(f32, f32)>,
}

/// The facts of a `Place`, gathered by the app each frame the banner shows.
#[derive(Default)]
pub struct PlaceFacts {
    pub maturity: &'static str,
    pub position: String,
    pub residents: Option<usize>,
    pub tile: Option<egui::TextureHandle>,
    pub pin: Option<(f32, f32)>,
}

impl PlaceFacts {
    pub fn place(&self) -> Place<'_> {
        Place {
            maturity: self.maturity,
            position: &self.position,
            residents: self.residents,
            tile: self.tile.as_ref(),
            pin: self.pin,
        }
    }

    /// What the viewer knows of the region `name`. `arrived`: it is the
    /// region we are in (its handshake and coarse locations are there);
    /// otherwise only the world map may know it, and its residents are asked
    /// for (MapItemRequest, throttled by the map).
    pub fn gather(
        world: &mut crate::world::World,
        tiles: &mut super::map_tiles::MapTiles,
        name: &str,
        position: Option<glam::Vec3>,
        arrived: bool,
    ) -> PlaceFacts {
        let mut facts = PlaceFacts::default();
        // @showloc: the classification, the arrival point, the head count and
        // the map tile each tell the place apart; the Legacy Viewer's progress
        // view (LLProgressView) shows none of them.
        if world.rlva.has("showloc") {
            return facts;
        }
        if let Some(pos) = position {
            facts.position = format!("{:.0}, {:.0}, {:.0}", pos.x, pos.y, pos.z);
        }
        let main = world.main_region.filter(|_| arrived);
        let grid = match main {
            Some(handle) => Some(((handle >> 32) as u32 / 256, (handle & 0xffff_ffff) as u32 / 256)),
            None => world.map.region_by_name(name),
        };
        let Some(key) = grid else {
            return facts;
        };
        // what the world map tells of the place (its tile, its classification
        // and head count before the arrival) follows @showworldmap
        // (RlvActions::canShowWorldMap, rlvactions.cpp), the residents around
        // once there @shownearby (RlvActions::canShowNearbyAgents): the
        // nearest Legacy pictures of them, the progress view naming none
        let map_shown = !world.rlva.has("showworldmap");
        let nearby_shown = !world.rlva.has("shownearby");
        let sim = world.map.sims.get(&key).filter(|_| map_shown);
        let (size_x, size_y) = region_size(
            main.and_then(|handle| world.regions.get(&handle))
                .map(|region| (region.heightmap.size_x, region.heightmap.size_y)),
            sim.map(|sim| (sim.size_x, sim.size_y)),
        );
        let (cells_x, cells_y) = super::map_tiles::region_cells(size_x, size_y);
        facts.maturity = match main.and_then(|h| world.regions.get(&h)).and_then(|r| r.info.as_ref()) {
            Some(info) => super::bars::maturity_name(info.sim_access),
            None => sim.map_or("", |s| super::bars::maturity_name(s.access)),
        };
        facts.residents = match main {
            Some(handle) if nearby_shown => world.coarse.get(&handle).map(Vec::len).filter(|n| *n > 0),
            None if map_shown => {
                world.map.want_agents(key);
                world
                    .map
                    .agents
                    .get(&key)
                    .map(|spots| spots.iter().map(|(_, _, count)| (*count).max(0) as usize).sum())
            }
            _ => None,
        };
        if map_shown {
            facts.tile = tiles.region_picture(key.0, key.1, cells_x, cells_y).ok();
            facts.pin = position.map(|pos| super::map_tiles::region_pin(pos.x, pos.y, size_x as f32, size_y as f32));
        }
        facts
    }
}

/// The region's size for its picture and pin: the larger of the heightmap's
/// (once there) and the map block's, so a region the heightmap still has at
/// its first 256 m does not show its south-west tile first; 256 m when
/// neither is known, at most `world::MAX_REGION_SIZE` a side.
fn region_size(heightmap: Option<(u32, u32)>, map: Option<(u32, u32)>) -> (u32, u32) {
    let (x, y) = match (heightmap, map) {
        (Some(h), Some(m)) => (h.0.max(m.0), h.1.max(m.1)),
        (one, other) => one.or(other).unwrap_or((256, 256)),
    };
    let most = crate::world::MAX_REGION_SIZE;
    (x.clamp(256, most), y.clamp(256, most))
}

/// The loading screen's map frame for a `w` x `h` region picture: as large
/// as a `side` square, in the picture's shape up to 2:1 (a var region wider
/// than it is deep keeps its proportions); a longer one is cut in its middle
/// (`sheet::cover_uv`). Returns the frame's size and the part shown.
fn map_frame(w: usize, h: usize, side: f32) -> (Vec2, Rect) {
    let aspect = (w.max(1) as f32 / h.max(1) as f32).clamp(0.5, 2.0);
    let size = Vec2::new(side * aspect.sqrt(), side / aspect.sqrt());
    (size, super::sheet::cover_uv(w, h, size))
}

/// Where the arrival pin (0..1 from the south-west corner) falls in `rect`,
/// which shows the `uv` part of the picture; `None` when it is cut away.
fn pin_at(rect: Rect, uv: Rect, (x, y): (f32, f32)) -> Option<Pos2> {
    let (u, t) = (x.clamp(0.0, 1.0), 1.0 - y.clamp(0.0, 1.0));
    (uv.x_range().contains(u) && uv.y_range().contains(t)).then(|| {
        Pos2::new(
            rect.left() + (u - uv.min.x) / uv.width() * rect.width(),
            rect.top() + (t - uv.min.y) / uv.height() * rect.height(),
        )
    })
}

/// Split a teleport destination "Region (x, y, z)" into the region and the
/// arrival point; a destination without a point (a landmark, home) is all
/// name.
pub fn split_destination(dest: &str) -> (&str, Option<glam::Vec3>) {
    let Some((name, point)) = dest.rsplit_once('(') else {
        return (dest.trim(), None);
    };
    let mut numbers = point.trim_end_matches(')').split(',').map(|n| n.trim().parse::<f32>());
    match (numbers.next(), numbers.next(), numbers.next(), numbers.next()) {
        (Some(Ok(x)), Some(Ok(y)), Some(Ok(z)), None) => (name.trim(), Some(glam::Vec3::new(x, y, z))),
        _ => (dest.trim(), None),
    }
}

/// The region a teleport screen names, and the arrival point it may show,
/// from the destination "Region (x, y, z)" (empty: the region we are in).
/// Under @showloc neither is told: the screen says what the location bar
/// says of the current region (RlvStrings::getString(RlvStringKeys::Hidden::
/// Region)); the Legacy Viewer's own progress view never names the place.
pub fn banner_place(world: &crate::world::World, dest: &str) -> (String, Option<glam::Vec3>) {
    if world.rlva.has("showloc") {
        return (world.rlva_region_label(), None);
    }
    let (region, point) = split_destination(dest);
    let name = if region.is_empty() {
        world.region_name()
    } else {
        region.to_owned()
    };
    (name, point)
}

/// Fade-out duration of the loading / teleport screens.
pub const FADE_SECONDS: f32 = 0.7;

/// The DREAMZ logo-style backdrop art, decoded once and cached in the context (the
/// same picture the login screen shows).
fn lounge_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique("dreamz_loading_bg");
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(tex);
    }
    static BYTES: &[u8] = include_bytes!("../../../../assets/branding/dreamz-login-bg.jpg");
    let img = image::load_from_memory(BYTES).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let tex = ctx.load_texture(
        "dreamz_loading_bg",
        egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

/// Paint the logo-style backdrop art cover-cropped over `rect`, veiled just enough
/// that the logo and text stay readable while the room stays visible.
fn paint_lounge(ctx: &egui::Context, painter: &egui::Painter, p: &Palette, rect: Rect, alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    match lounge_texture(ctx) {
        Some(tex) => {
            let [tw, th] = tex.size();
            let (ta, ra) = (tw as f32 / th.max(1) as f32, rect.width() / rect.height().max(1.0));
            let uv = if ta > ra {
                let k = ra / ta;
                Rect::from_min_max(Pos2::new(0.5 - k * 0.5, 0.0), Pos2::new(0.5 + k * 0.5, 1.0))
            } else {
                let k = ta / ra;
                Rect::from_min_max(Pos2::new(0.0, 0.5 - k * 0.5), Pos2::new(1.0, 0.5 + k * 0.5))
            };
            painter.image(tex.id(), rect, uv, super::widgets::PICTURE_TINT.gamma_multiply(a));
            let veil = Color32::from_rgba_unmultiplied(p.navy.r(), p.navy.g(), p.navy.b(), 64);
            painter.rect_filled(rect, egui::CornerRadius::ZERO, veil.gamma_multiply(a));
        }
        None => {
            painter.rect_filled(rect, egui::CornerRadius::ZERO, p.navy.gamma_multiply(a));
        }
    }
}

/// Background of the loading screens: the last view (blurred) when that
/// setting is on, else the DREAMZ logo-style backdrop art.
pub fn draw_backdrop(ui: &egui::Ui, p: &Palette, backdrop: Option<&super::backdrop::Backdrop>) {
    let rect = ui.ctx().content_rect();
    let painter = ui.ctx().layer_painter(egui::LayerId::background());
    if !backdrop.is_some_and(|b| b.paint(&painter, p, rect, 1.0)) {
        paint_lounge(ui.ctx(), &painter, p, rect, 1.0);
    }
    // DREAMZ .38: the picked login theme carries into loading.
    let t = ui.ctx().input(|i| i.time) as f32;
    super::login::paint_login_theme(ui.ctx(), &painter, rect, t);
}

/// Rectangle blending two colors: left to right when `horizontal`, else top
/// to bottom.
pub(crate) fn gradient_rect(painter: &egui::Painter, r: Rect, a: Color32, b: Color32, horizontal: bool) {
    let mut m = Mesh::default();
    let v = |pos: Pos2, color: Color32| Vertex { pos, uv: WHITE_UV, color };
    let (right_top, left_bottom) = if horizontal { (b, a) } else { (a, b) };
    m.vertices.push(v(r.left_top(), a));
    m.vertices.push(v(r.right_top(), right_top));
    m.vertices.push(v(r.right_bottom(), b));
    m.vertices.push(v(r.left_bottom(), left_bottom));
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(m));
}

/// The filled part of a progress track. `fraction` None = moving segment
/// (unknown duration).
fn progress_fill(r: Rect, fraction: Option<f32>, t: f32) -> Rect {
    match fraction {
        Some(f) => Rect::from_min_size(r.min, Vec2::new(r.width() * f.clamp(0.0, 1.0), r.height())),
        None => {
            let seg = r.width() * 0.28;
            let u = 0.5 - 0.5 * (t * 2.2).cos();
            Rect::from_min_size(Pos2::new(r.left() + (r.width() - seg) * u, r.top()), Vec2::new(seg, r.height()))
        }
    }
}

/// One diamond gem (a rotated square) centred at `at`.
fn gem(painter: &egui::Painter, at: Pos2, radius: f32, fill: Color32, stroke: egui::Stroke) {
    let points = vec![
        at + Vec2::new(0.0, -radius),
        at + Vec2::new(radius * 0.72, 0.0),
        at + Vec2::new(0.0, radius),
        at + Vec2::new(-radius * 0.72, 0.0),
    ];
    painter.add(Shape::convex_polygon(points, fill, stroke));
}

/// A little diamond butterfly: two pairs of jewel wings flapping around
/// a slim body. `flap` 0..1 folds the wings toward the body; `flip`
/// mirrors it for the direction of travel.
fn butterfly(painter: &egui::Painter, p: &Palette, at: Pos2, size: f32, flap: f32, flip: f32, alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    let spread = 0.25 + 0.75 * flap;
    for side in [-1.0_f32, 1.0] {
        let dir = side * flip;
        for (lift, reach, color) in [(-0.55, 1.0, p.violet_light), (0.45, 0.72, p.teal)] {
            let wing = vec![
                at,
                at + Vec2::new(dir * size * reach * 0.55 * spread, size * lift - size * 0.42),
                at + Vec2::new(dir * size * (reach + 0.18) * spread, size * lift - size * 0.3),
                at + Vec2::new(dir * size * (reach + 0.26) * spread, size * lift + size * 0.08),
                at + Vec2::new(dir * size * 0.72 * spread, size * lift + size * 0.34),
                at + Vec2::new(dir * size * 0.3 * spread, size * lift + size * 0.4),
            ];
            painter.add(Shape::convex_polygon(
                wing,
                color.gamma_multiply(0.82 * a),
                egui::Stroke::new(1.0, p.ink.gamma_multiply(0.75 * a)),
            ));
        }
        // a diamond dot on each upper wing
        gem(
            painter,
            at + Vec2::new(dir * size * 0.62 * spread, -size * 0.42),
            size * 0.13,
            p.ink.gamma_multiply(0.95 * a),
            egui::Stroke::NONE,
        );
    }
    painter.line_segment(
        [at + Vec2::new(0.0, -size * 0.5), at + Vec2::new(0.0, size * 0.62)],
        egui::Stroke::new((size * 0.14).max(1.2), p.ink.gamma_multiply(a)),
    );
    painter.circle_filled(at + Vec2::new(0.0, -size * 0.58), size * 0.16, p.ink.gamma_multiply(a));
}

/// The jeweled progress bar: a dark glass track with a row of diamond
/// gems along it. Gems the fill has reached light up electric blue and
/// silver, twinkling; the rest stay dim outlines. `fraction` None is
/// the moving segment of an unknown duration.
fn jeweled_bar(painter: &egui::Painter, p: &Palette, track: Rect, fraction: Option<f32>, t: f32, alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    let radius = egui::CornerRadius::same((track.height() * 0.5) as u8);
    let glass = Color32::from_rgba_unmultiplied(p.navy.r(), p.navy.g(), p.navy.b(), 178);
    painter.rect_filled(track, radius, glass.gamma_multiply(a));
    painter.rect_stroke(
        track,
        radius,
        egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.55 * a)),
        egui::StrokeKind::Inside,
    );
    let inner = track.shrink(3.0);
    let fill = progress_fill(inner, fraction, t);
    if fill.width() >= 2.0 {
        let fill_radius = egui::CornerRadius::same((fill.height() * 0.5) as u8);
        painter.rect_filled(fill, fill_radius, p.violet.gamma_multiply(0.92 * a));
        let clipped = painter.with_clip_rect(fill.intersect(painter.clip_rect()));
        gradient_rect(&clipped, fill, p.violet.gamma_multiply(0.0), p.teal.gamma_multiply(0.85 * a), true);
        // glossy top half, like light on a jewel
        let gloss = Rect::from_min_size(fill.min, Vec2::new(fill.width(), fill.height() * 0.45));
        gradient_rect(&clipped, gloss, p.ink.gamma_multiply(0.35 * a), Color32::TRANSPARENT, false);
    }
    // a wider track (the bottom strip) carries more diamonds, so the
    // row reads as a line of gems rather than a sparse dotted bar
    let gems = ((track.width() / 34.0) as usize).clamp(21, 41);
    for i in 0..gems {
        let u = i as f32 / (gems - 1) as f32;
        let at = Pos2::new(track.left() + 12.0 + u * (track.width() - 24.0), track.center().y);
        let lit = at.x <= fill.right() && fill.width() >= 2.0;
        if lit {
            let tw = 0.5 + 0.5 * (t * 2.6 + i as f32 * 1.7).sin();
            let color = if i % 2 == 0 { p.ink } else { p.teal };
            super::aurora_bg::radial_glow(painter, at, 11.0, p.violet_light, (0.25 + 0.3 * tw) * a);
            gem(
                painter,
                at,
                5.2 + 1.3 * tw,
                color.gamma_multiply(a),
                egui::Stroke::new(1.0, p.violet.gamma_multiply(a)),
            );
        } else {
            gem(
                painter,
                at,
                4.6,
                glass.gamma_multiply(a),
                egui::Stroke::new(1.0, p.muted.gamma_multiply(0.55 * a)),
            );
        }
    }
}

/// What starts a fact about the place: an icon or a colored letter.
enum Lead<'a> {
    Icon(&'a str),
    Letter(&'a str, Color32, Color32),
}

/// Paint a fact as a chip from its top left corner; returns its width.
#[allow(clippy::too_many_arguments)]
fn chip(painter: &egui::Painter, p: &Palette, at: Pos2, k: f32, lead: Lead, text: &str, alpha: f32, radius: egui::CornerRadius) -> f32 {
    let height = 24.0 * k;
    let pad = 8.0 * k;
    let mark = 14.0 * k;
    let ink = p.ink.gamma_multiply(alpha);
    let galley = painter.layout_no_wrap(text.to_owned(), egui::FontId::proportional(12.5 * k), ink);
    let width = pad + mark + 6.0 * k + galley.size().x + pad;
    let rect = Rect::from_min_size(at, Vec2::new(width, height));
    let face = Color32::from_rgba_unmultiplied(p.panel.r(), p.panel.g(), p.panel.b(), 168);
    painter.rect_filled(rect, radius, face.gamma_multiply(alpha));
    let mark_rect = Rect::from_center_size(Pos2::new(rect.left() + pad + mark / 2.0, rect.center().y), Vec2::splat(mark));
    match lead {
        Lead::Icon(name) => {
            if let Some(texture) = super::icons::global(name) {
                painter.image(
                    texture.id(),
                    mark_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    p.violet_light.gamma_multiply(alpha),
                );
            }
        }
        Lead::Letter(letter, bg, fg) => {
            painter.rect_filled(
                mark_rect,
                super::widgets::inner_radius(&painter.ctx().global_style().visuals),
                bg.gamma_multiply(alpha),
            );
            let fg = fg.gamma_multiply(alpha);
            let letter = painter.layout_no_wrap(letter.to_owned(), egui::FontId::proportional(mark * 0.74), fg);
            super::widgets::paint_ink_centered(painter, letter, mark_rect.center(), fg);
        }
    }
    let text_at = Pos2::new(mark_rect.right() + 6.0 * k, rect.center().y);
    super::widgets::paint_ink_left(painter, galley, text_at, ink);
    width
}

/// The shared DREAMZ banner over `screen`: the place in a glass card
/// at the top over the backdrop art, a smaller centred round logo and
/// script wordmark, and the diamond progress in a wide strip along
/// the bottom. Painted by hand so everything fades with `alpha`.
/// Returns the point facing the brand at the top right (for an
/// optional button).
#[allow(clippy::too_many_arguments)]
fn banner(
    ctx: &egui::Context,
    painter: &egui::Painter,
    p: &Palette,
    screen: Rect,
    logo: Option<&egui::TextureHandle>,
    label: &str,
    name: &str,
    stage: &str,
    fraction: Option<f32>,
    place: &Place,
    t: f32,
    alpha: f32,
) -> Pos2 {
    let a = alpha.clamp(0.0, 1.0);
    // sizes follow the window: designed at 900 px of height
    let k = (screen.height() / 900.0).clamp(0.7, 1.5);
    let margin = 48.0 * k;
    let radius = ctx.global_style().visuals.window_corner_radius;
    let centre_x = screen.center().x;

    // a soft dark pool behind the centred logo, so the cute backdrop
    // stays visible around it (and behind the top card) while every
    // word stays readable
    let pool = Rect::from_center_size(
        Pos2::new(centre_x, screen.top() + screen.height() * 0.46),
        Vec2::new((680.0 * k).min(screen.width() * 0.9), screen.height() * 0.72),
    );
    super::aurora_bg::radial_glow(painter, pool.center(), pool.width() * 0.52, p.navy, 0.55 * a);

    // twinkling diamond sparkles, falling diamonds and flying
    // butterflies over the logo-style backdrop
    super::login::dreamz_sparkles(painter, screen, t, 48, a);
    super::login::dreamz_animated_overlay(painter, screen, t, a);

    // the place being loaded, in a glass card at the top: label, the
    // last location / destination written large, and its fact chips
    let mut facts: Vec<(Lead, String)> = Vec::new();
    if let Some((letter, bg, fg)) = super::widgets::maturity_style(p, place.maturity) {
        facts.push((Lead::Letter(letter, bg, fg), place.maturity.to_owned()));
    }
    if !place.position.is_empty() {
        facts.push((Lead::Icon("map-pin-filled"), place.position.to_owned()));
    }
    if let Some(count) = place.residents {
        facts.push((Lead::Icon("users"), aurora_i18n::tr!("loading-residents", count = count)));
    }
    if !label.is_empty() || !name.is_empty() {
        let card_width = (720.0 * k).min(screen.width() * 0.86);
        let mut card_height = 22.0 * k;
        if !label.is_empty() {
            card_height += 20.0 * k;
        }
        if !name.is_empty() {
            card_height += 46.0 * k;
        }
        if !facts.is_empty() {
            card_height += 36.0 * k;
        }
        let card = Rect::from_center_size(
            Pos2::new(centre_x, screen.top() + 26.0 * k + card_height * 0.5),
            Vec2::new(card_width, card_height),
        );
        let glass = Color32::from_rgba_unmultiplied(p.navy.r(), p.navy.g(), p.navy.b(), 150);
        painter.rect_filled(card, radius, glass.gamma_multiply(a));
        painter.rect_stroke(
            card,
            radius,
            egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.55 * a)),
            egui::StrokeKind::Inside,
        );
        // little diamonds on the card corners, twinkling
        for (i, at) in [card.left_top(), card.right_top(), card.left_bottom(), card.right_bottom()]
            .into_iter()
            .enumerate()
        {
            let tw = 0.5 + 0.5 * (t * 2.4 + i as f32 * 1.9).sin();
            gem(
                painter,
                at,
                (4.0 + 1.4 * tw) * k,
                if i % 2 == 0 { p.ink } else { p.teal }.gamma_multiply(a),
                egui::Stroke::new(1.0, p.violet.gamma_multiply(a)),
            );
        }
        let mut y = card.top() + 12.0 * k;
        if !label.is_empty() {
            let accent = p.violet_light.gamma_multiply(a);
            let mut job = egui::text::LayoutJob::default();
            job.append(
                &label.ui_upper(),
                0.0,
                egui::TextFormat {
                    font_id: egui::FontId::proportional(11.5 * k),
                    color: accent,
                    extra_letter_spacing: 1.6 * k,
                    ..Default::default()
                },
            );
            let galley = painter.layout_job(job);
            painter.galley(Pos2::new(centre_x - galley.size().x / 2.0, y), galley.clone(), accent);
            y += galley.size().y + 4.0 * k;
        }
        if !name.is_empty() {
            let ink = p.ink.gamma_multiply(a);
            let room = (card_width - 48.0 * k).max(160.0);
            let mut size = 34.0 * k;
            let mut galley = painter.layout_no_wrap(name.to_owned(), egui::FontId::proportional(size), ink);
            if galley.size().x > room {
                size = (size * room / galley.size().x).max(19.0 * k);
                galley = painter.layout_no_wrap(name.to_owned(), egui::FontId::proportional(size), ink);
            }
            painter.galley(Pos2::new(centre_x - galley.size().x / 2.0, y), galley.clone(), ink);
            y += galley.size().y + 8.0 * k;
        }
        if !facts.is_empty() {
            // measure first (chip widths follow the same arithmetic), then centre
            let widths: Vec<f32> = facts
                .iter()
                .map(|(_, text)| {
                    let galley = painter.layout_no_wrap(text.clone(), egui::FontId::proportional(12.5 * k), p.ink);
                    8.0 * k + 14.0 * k + 6.0 * k + galley.size().x + 8.0 * k
                })
                .collect();
            let total: f32 = widths.iter().sum::<f32>() + 6.0 * k * (facts.len() - 1) as f32;
            let mut x = centre_x - total / 2.0;
            for ((lead, text), width) in facts.into_iter().zip(widths) {
                chip(painter, p, Pos2::new(x, y), k, lead, &text, a, radius);
                x += width + 6.0 * k;
            }
        }
    }

    // the round butterfly logo, smaller now, breathing glow and jewel rings
    let logo_size = (128.0 * k).min(screen.height() * 0.19).min(screen.width() * 0.34);
    let logo_centre = Pos2::new(centre_x, screen.top() + screen.height() * 0.42);
    let breathe = 0.5 + 0.5 * (t * 1.1).sin();
    super::aurora_bg::radial_glow(
        painter,
        logo_centre,
        logo_size * (0.78 + 0.08 * breathe),
        p.violet,
        (0.34 + 0.22 * breathe) * a,
    );
    for (grow, width, opacity) in [(10.0, 1.6, 0.65), (20.0 + 7.0 * breathe, 1.0, 0.3)] {
        painter.circle_stroke(
            logo_centre,
            logo_size * 0.5 + grow * k,
            egui::Stroke::new(width * k, p.violet_light.gamma_multiply(opacity * a)),
        );
    }
    // small gems riding the outer ring
    for i in 0..12 {
        let angle = i as f32 / 12.0 * std::f32::consts::TAU + t * 0.12;
        let at = logo_centre + Vec2::angled(angle) * (logo_size * 0.5 + (20.0 + 7.0 * breathe) * k);
        let tw = 0.5 + 0.5 * (t * 2.2 + i as f32 * 2.4).sin();
        gem(
            painter,
            at,
            (2.6 + 1.6 * tw) * k,
            if i % 2 == 0 { p.ink } else { p.teal }.gamma_multiply(a),
            egui::Stroke::NONE,
        );
    }
    if let Some(l) = logo {
        let rect = Rect::from_center_size(logo_centre, Vec2::splat(logo_size));
        painter.image(
            l.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            super::widgets::PICTURE_TINT.gamma_multiply(a),
        );
    }
    super::login::dreamz_sparkles(
        painter,
        Rect::from_center_size(logo_centre, Vec2::splat(logo_size * 1.5)),
        t + 3.1,
        18,
        a,
    );

    // butterflies fluttering their paths around the logo
    for (phase, speed, rx, ry, size) in [
        (0.0_f32, 0.42_f32, 0.86_f32, 0.42_f32, 17.0_f32),
        (2.4, 0.55, 1.05, 0.55, 13.0),
        (4.6, 0.34, 0.7, 0.66, 11.0),
    ] {
        let angle = t * speed + phase;
        let at = logo_centre
            + Vec2::new(
                angle.cos() * logo_size * rx,
                (angle * 1.35).sin() * logo_size * ry - logo_size * 0.12,
            );
        let heading = if (angle + 0.05).cos() > angle.cos() { 1.0 } else { -1.0 };
        let flap = 0.5 + 0.5 * (t * 9.0 + phase * 3.0).sin();
        butterfly(painter, p, at, size * k, flap, heading, a);
    }

    // script wordmark under the logo, silver into electric blue
    let mut y = logo_centre.y + logo_size * 0.5 + 22.0 * k;
    let family = super::fonts::script(ctx).unwrap_or(egui::FontFamily::Proportional);
    let script_size = 48.0 * k;
    let mut job = egui::text::LayoutJob::default();
    for (text, color) in [("Dreamz ", p.ink), ("Viewer", p.violet_light)] {
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::new(script_size, family.clone()),
                color: color.gamma_multiply(a),
                ..Default::default()
            },
        );
    }
    let wordmark = painter.layout_job(job);
    let glow = p.violet.gamma_multiply((0.35 + 0.3 * breathe) * a);
    for offset in [Vec2::new(0.0, 3.0), Vec2::new(-2.0, 0.0), Vec2::new(2.0, 0.0)] {
        painter.galley(Pos2::new(centre_x - wordmark.size().x / 2.0, y) + offset, wordmark.clone(), glow);
    }
    painter.galley(
        Pos2::new(centre_x - wordmark.size().x / 2.0, y),
        wordmark.clone(),
        p.ink.gamma_multiply(a),
    );
    y += wordmark.size().y + 2.0 * k;
    let tagline = painter.layout_no_wrap(
        "Your World. Your Vision.".to_owned(),
        egui::FontId::new(22.0 * k, family),
        p.violet_pale.gamma_multiply(a),
    );
    painter.galley(
        Pos2::new(centre_x - tagline.size().x / 2.0, y),
        tagline.clone(),
        p.violet_pale.gamma_multiply(a),
    );

    // progress along the bottom, where Aurora put its line of light:
    // a wide glass strip holding the figures/stage line and a row of
    // diamonds that light up as loading fills
    let strip_width = (1100.0 * k).min(screen.width() - margin * 1.2);
    let strip_height = 78.0 * k;
    let strip = Rect::from_center_size(
        Pos2::new(centre_x, screen.bottom() - 30.0 * k - strip_height * 0.5),
        Vec2::new(strip_width, strip_height),
    );
    let glass = Color32::from_rgba_unmultiplied(p.navy.r(), p.navy.g(), p.navy.b(), 165);
    painter.rect_filled(strip, radius, glass.gamma_multiply(a));
    painter.rect_stroke(
        strip,
        radius,
        egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.55 * a)),
        egui::StrokeKind::Inside,
    );
    // figures and stage, one cute centred line inside the strip
    let mut line = String::new();
    if let Some(f) = fraction {
        line.push_str(&aurora_i18n::number_text(&format!("{:.0}", f.clamp(0.0, 1.0) * 100.0)));
        line.push_str(" %");
    }
    if !stage.is_empty() {
        if !line.is_empty() {
            line.push_str("  ·  ");
        }
        line.push_str(stage);
    }
    if !line.is_empty() {
        let muted = p.violet_pale.gamma_multiply(a);
        let galley = painter.layout_no_wrap(line, egui::FontId::proportional(13.5 * k), muted);
        painter.galley(
            Pos2::new(centre_x - galley.size().x / 2.0, strip.top() + 10.0 * k),
            galley.clone(),
            muted,
        );
    }
    let track = Rect::from_center_size(
        Pos2::new(centre_x, strip.bottom() - 24.0 * k),
        Vec2::new(strip_width - 36.0 * k, 24.0 * k),
    );
    jeweled_bar(painter, p, track, fraction, t, a);

    // right, above the bottom strip: the region on the world map, in
    // a jewel frame
    if let Some(tile) = place.tile {
        let [w, h] = tile.size();
        let (size, uv) = map_frame(w, h, 104.0 * k);
        let rect = Rect::from_min_size(Pos2::new(screen.right() - margin - size.x, strip.top() - 14.0 * k - size.y), size);
        let mut shadow = ctx.global_style().visuals.window_shadow;
        shadow.color = shadow.color.gamma_multiply(a);
        painter.add(shadow.as_shape(rect, radius));
        painter
            .add(egui::epaint::RectShape::filled(rect, radius, super::widgets::PICTURE_TINT.gamma_multiply(a)).with_texture(tile.id(), uv));
        painter.rect_stroke(
            rect,
            radius,
            egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.6 * a)),
            egui::StrokeKind::Inside,
        );
        if let Some(at) = place.pin.and_then(|pin| pin_at(rect, uv, pin)) {
            let pulse = 0.6 + 0.4 * (t * 2.4).sin().abs();
            super::aurora_bg::radial_glow(&painter.with_clip_rect(rect), at, 16.0 * k, p.violet_light, 0.7 * pulse * a);
            gem(
                painter,
                at,
                5.0 * k,
                p.ink.gamma_multiply(a),
                egui::Stroke::new(1.0, p.violet.gamma_multiply(a)),
            );
        }
    }
    Pos2::new(screen.right() - margin, screen.top() + margin * 0.85)
}

/// The stage line of the loading screen: the stage alone until the region
/// is known, then with what has arrived of it.
pub fn stage_line(stage: &str, region: &str, terrain: f32, objects: usize, textures: (usize, usize)) -> String {
    if region.is_empty() {
        return stage.to_owned();
    }
    aurora_i18n::tr!(
        "status-terrain-objects-textures",
        value0 = stage.to_string(),
        value1 = aurora_i18n::number_text(&format!("{:.0}", terrain * 100.0)),
        value2 = format!("{objects}"),
        value3 = format!("{}", textures.0),
        value4 = format!("{}", textures.1)
    )
}

/// What a banner says under its title. The app keeps it while the screen
/// fades out, so that the screen leaves as it was: a line or a fact that
/// came or went during the fade made the others jump.
pub struct BannerText {
    pub name: String,
    pub stage: String,
    pub facts: PlaceFacts,
}

/// The loading animation clock: capped at ~20 fps so load-in stays
/// fast. Under Reduce animations (stashed by the login screens) the
/// sparkles, butterflies and glow freeze at a still, lit frame; the
/// screen still repaints a few times a second so progress figures and
/// gems keep moving.
fn dreamz_clock(ctx: &egui::Context) -> f32 {
    if super::login::dreamz_animate(ctx) {
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        ctx.input(|i| i.time) as f32
    } else {
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
        1.7
    }
}

/// Loading screen between login and the first rendered frames.
pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    logo: Option<&egui::TextureHandle>,
    backdrop: Option<&super::backdrop::Backdrop>,
    info: &LoadingInfo,
    place: &Place,
) -> bool {
    draw_backdrop(ui, p, backdrop);
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::unique("loading_splash")));
    let t = dreamz_clock(&ctx);
    let detail = stage_line(info.stage, info.region, info.terrain, info.objects, info.textures);
    let corner = banner(
        &ctx,
        &painter,
        p,
        screen,
        logo,
        aurora_i18n::tr!("common-loading-world"),
        info.region,
        &detail,
        Some(info.fraction),
        place,
        t,
        1.0,
    );
    let mut cancel = false;
    if info.elapsed > 20.0 {
        egui::Area::new(egui::Id::unique("loading_cancel"))
            .pivot(egui::Align2::RIGHT_CENTER)
            .fixed_pos(corner)
            .show(&ctx, |ui| {
                let label = aurora_i18n::tr!("common-cancel");
                let kind = super::widgets::ActionKind::Flat;
                if super::widgets::action_button(ui, p, "x", label, kind, Vec2::new(0.0, 28.0)).clicked() {
                    cancel = true;
                }
            });
    }
    cancel
}

/// Teleport screen over the world (and the end of the loading screen fading
/// out): the same banner. With `cancel`, the Cancel button of the login
/// screen in the same corner (LLProgressView's cancel_btn); true when it was
/// pressed.
#[allow(clippy::too_many_arguments)]
pub fn teleport_overlay(
    ctx: &egui::Context,
    p: &Palette,
    logo: Option<&egui::TextureHandle>,
    backdrop: Option<&super::backdrop::Backdrop>,
    title: &str,
    dest: &str,
    detail: &str,
    fraction: Option<f32>,
    alpha: f32,
    place: &Place,
    cancel: bool,
) -> bool {
    let a = alpha.clamp(0.0, 1.0);
    let rect = ctx.content_rect();
    let t = dreamz_clock(ctx);
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("teleport_overlay"));
    egui::Area::new(layer.id)
        .order(layer.order)
        .fixed_pos(rect.min)
        .fade_in(false)
        .interactable(a > 0.5)
        .show(ctx, |ui| {
            // swallow clicks while it covers the screen
            ui.allocate_exact_size(rect.size(), egui::Sense::click_and_drag());
        });
    // Painted on the layer of the area, not through its `Ui`: egui hides a
    // new area for its first frame (sizing pass), and the world showed for
    // that frame between the loading screen and its fade out.
    let painter = ctx.layer_painter(layer).with_clip_rect(rect);
    if !backdrop.is_some_and(|b| b.paint(&painter, p, rect, a)) {
        paint_lounge(ctx, &painter, p, rect, a);
    }
    let corner = banner(ctx, &painter, p, rect, logo, title, dest, detail, fraction, place, t, a);
    let mut pressed = false;
    if cancel && a > 0.5 {
        let area = egui::Area::new(egui::Id::unique("teleport_cancel"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::RIGHT_CENTER)
            .fixed_pos(corner)
            .show(ctx, |ui| {
                let label = aurora_i18n::tr!("common-cancel");
                let kind = super::widgets::ActionKind::Flat;
                pressed = super::widgets::action_button(ui, p, "x", label, kind, Vec2::new(0.0, 28.0)).clicked();
            });
        // above the screen's own area, which a click on it raises
        ctx.move_to_top(area.response.layer_id);
    }
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destination_splits_into_region_and_arrival_point() {
        assert_eq!(
            split_destination("Lagune Boréale (128, 64, 30)"),
            ("Lagune Boréale", Some(glam::Vec3::new(128.0, 64.0, 30.0)))
        );
        assert_eq!(split_destination("(12, 34, 56)"), ("", Some(glam::Vec3::new(12.0, 34.0, 56.0))));
        // a name with parentheses of its own, a landmark, nothing
        assert_eq!(split_destination("Port (nord)"), ("Port (nord)", None));
        assert_eq!(split_destination("Domicile"), ("Domicile", None));
        assert_eq!(split_destination(""), ("", None));
    }

    /// @showloc: the screen tells neither the destination nor a fact of it.
    #[test]
    fn rlva_showloc_hides_the_destination_and_its_facts() {
        let mut world = crate::world::World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        for event in crate::demo::events() {
            world.apply(event);
        }
        let here = world.region_name();
        assert!(!here.is_empty());
        let point = glam::Vec3::new(128.0, 64.0, 30.0);
        assert_eq!(banner_place(&world, "Lagune (128, 64, 30)"), ("Lagune".to_owned(), Some(point)));
        assert_eq!(banner_place(&world, ""), (here.clone(), None));
        let mut tiles = crate::ui::map_tiles::MapTiles::new();
        let facts = PlaceFacts::gather(&mut world, &mut tiles, &here, Some(point), true);
        assert_eq!(facts.position, "128, 64, 30");
        assert!(facts.pin.is_some());

        world.rlva.configure(true);
        assert!(world.rlva.receive(&aurora_net::ChatMessage {
            from_name: "Fixture".into(),
            source_id: uuid::Uuid::from_u128(99),
            owner_id: uuid::Uuid::nil(),
            source_type: aurora_net::ChatSourceType::Object,
            chat_type: aurora_net::ChatType::OwnerSay,
            region: None,
            position: glam::Vec3::ZERO,
            message: "@showloc=n".into(),
        }));
        for dest in ["Lagune (128, 64, 30)", "Lagune", ""] {
            let (name, arrival) = banner_place(&world, dest);
            assert!(!name.contains("Lagune") && name != here && !name.is_empty(), "{dest:?}: {name}");
            assert_eq!(arrival, None);
        }
        let facts = PlaceFacts::gather(&mut world, &mut tiles, &here, Some(point), true);
        assert!(facts.position.is_empty() && facts.maturity.is_empty());
        assert!(facts.residents.is_none() && facts.tile.is_none() && facts.pin.is_none());
    }

    #[test]
    fn the_teleport_screen_paints_in_its_first_frame() {
        // the loading screen hands over to it at full opacity: a frame
        // without it shows the world between the two
        let ctx = egui::Context::default();
        let p = crate::theme::Theme::default().palette();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))),
                ..Default::default()
            },
            |ui| {
                teleport_overlay(
                    ui.ctx(),
                    &p,
                    None,
                    None,
                    "Loading",
                    "Lagune",
                    "Scene",
                    Some(1.0),
                    1.0,
                    &Place::default(),
                    false,
                );
            },
        );
        output.textures_delta.clear();
        let painted = output.shapes.iter().any(|clipped| match &clipped.shape {
            Shape::Text(text) => text.galley.text() == "Lagune",
            _ => false,
        });
        assert!(painted, "the region name is not painted in the first frame");
    }

    #[test]
    fn the_teleport_screen_cancel_button_takes_the_click() {
        // the screen's own area swallows clicks over the whole window: the
        // button must stay above it, also after a click on the screen
        let ctx = egui::Context::default();
        let p = crate::theme::Theme::default().palette();
        let label = aurora_i18n::tr!("common-cancel");
        let frame = |events: Vec<egui::Event>| {
            let mut pressed = false;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    pressed = teleport_overlay(
                        ui.ctx(),
                        &p,
                        None,
                        None,
                        "Teleport",
                        "Lagune",
                        "Scene",
                        Some(0.2),
                        1.0,
                        &Place::default(),
                        true,
                    )
                },
            );
            output.textures_delta.clear();
            let at = output.shapes.iter().find_map(|clipped| match &clipped.shape {
                Shape::Text(text) if text.galley.text() == label => Some(text.visual_bounding_rect().center()),
                _ => None,
            });
            (pressed, at)
        };
        let click = |at: Pos2| {
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            [
                vec![egui::Event::PointerMoved(at)],
                vec![button(true)],
                vec![button(false)],
                Vec::new(),
            ]
        };
        frame(Vec::new());
        let (_, at) = frame(Vec::new());
        let at = at.expect("the Cancel button is painted");
        // a click on the screen first, away from the button
        for events in click(Pos2::new(600.0, 450.0)) {
            assert!(!frame(events).0);
        }
        let pressed = click(at).into_iter().any(|events| frame(events).0);
        assert!(pressed, "the click on Cancel reached the screen behind it");
    }

    /// The facts the world map tells (tile, arrival pin, a remote head
    /// count) follow @showworldmap, the residents around the arrival
    /// @shownearby; the name stays without @showloc.
    #[test]
    fn rlva_map_and_nearby_rules_hide_their_facts() {
        let mut world = crate::world::rlva_location_tests::showloc_world();
        world.rlva_console_input("@showloc=y");
        let here = world.region_name();
        let main = world.main_region.expect("arrived");
        world
            .coarse
            .insert(main, vec![(uuid::Uuid::from_u128(77), glam::Vec3::new(10.0, 10.0, 20.0))]);
        let point = glam::Vec3::new(128.0, 64.0, 30.0);
        let mut tiles = crate::ui::map_tiles::MapTiles::new();
        let facts = PlaceFacts::gather(&mut world, &mut tiles, &here, Some(point), true);
        assert!(facts.residents.is_some() && facts.pin.is_some());
        world.rlva_console_input("@shownearby=n");
        let facts = PlaceFacts::gather(&mut world, &mut tiles, &here, Some(point), true);
        assert!(facts.residents.is_none(), "@shownearby");
        assert!(facts.pin.is_some() && facts.position == "128, 64, 30");
        world.rlva_console_input("@shownearby=y");
        world.rlva_console_input("@showworldmap=n");
        let facts = PlaceFacts::gather(&mut world, &mut tiles, &here, Some(point), true);
        assert!(facts.tile.is_none() && facts.pin.is_none(), "@showworldmap");
        assert!(facts.residents.is_some(), "the residents around are not the map's");
        assert_eq!(banner_place(&world, ""), (here, None));
    }

    /// A var region's picture keeps its shape on the loading screen: a
    /// 512 x 256 m region is drawn twice as wide as deep, whole, and its
    /// pin lands where the arrival point is.
    #[test]
    fn the_loading_map_keeps_the_region_shape() {
        let (size, uv) = map_frame(512, 256, 132.0);
        assert!((size.x / size.y - 2.0).abs() < 1e-3, "{size:?}");
        assert!((size.x * size.y - 132.0 * 132.0).abs() < 1.0, "the same area as the square");
        assert_eq!(uv, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)));
        let rect = Rect::from_min_size(Pos2::ZERO, size);
        let at = pin_at(rect, uv, super::super::map_tiles::region_pin(384.0, 64.0, 512.0, 256.0)).expect("on the picture");
        assert!((at.x - size.x * 0.75).abs() < 1e-3 && (at.y - size.y * 0.75).abs() < 1e-3, "{at:?}");
        // a square region is the square of before
        let (size, _) = map_frame(256, 256, 132.0);
        assert_eq!(size, Vec2::splat(132.0));
        // past 2:1 the middle is shown and a pin near the cut edge is hidden
        let (size, uv) = map_frame(1024, 256, 132.0);
        assert!((size.x / size.y - 2.0).abs() < 1e-3);
        assert!((uv.min.x - 0.25).abs() < 1e-3 && (uv.max.x - 0.75).abs() < 1e-3, "{uv:?}");
        let rect = Rect::from_min_size(Pos2::ZERO, size);
        assert!(pin_at(rect, uv, (0.1, 0.5)).is_none());
        assert!(pin_at(rect, uv, (0.5, 0.5)).is_some());
    }

    /// A region's size is the larger of the heightmap's and the map
    /// block's, within 256 m and the largest region.
    #[test]
    fn the_region_size_takes_the_larger_and_stays_in_bounds() {
        assert_eq!(
            region_size(Some((256, 256)), Some((512, 256))),
            (512, 256),
            "heightmap not grown yet"
        );
        assert_eq!(region_size(Some((1024, 512)), None), (1024, 512));
        assert_eq!(region_size(None, Some((512, 768))), (512, 768));
        assert_eq!(region_size(None, None), (256, 256));
        assert_eq!(
            region_size(None, Some((65520, 0))),
            (4096, 256),
            "a map block's size past any region"
        );
    }
}
