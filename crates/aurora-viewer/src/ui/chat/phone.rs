//! DREAMZ phone conversations: the Conversations window as an iPhone,
//! with iPhone bottom tabs -- Contacts, Messages, Calls -- inside the
//! phone. Messages shows only current messages: nearby chat and every
//! open conversation (pinned first) with its last message and unread
//! count, never the friend list. Contacts is the friend list
//! (online first, searchable, message or voice-call from the row).
//! Calls shows a ringing invitation (answer / decline), the call in
//! progress (tap to open it, hang up), and the voice calls seen this
//! session, newest first, each callable again. Tapping a conversation
//! or a contact opens its iMessage thread inside the same phone, with
//! a back chevron to Messages; the bottom tabs stay in sight. The
//! thread itself is the classic pane (`super::classic_pane`): the same
//! bubbles, receipts, typing bubble, call strip and field.

use super::{ChatUi, ConvAction, PhoneApp, presence, sidebar};
use crate::theme::Palette;
use crate::world::World;
use std::collections::HashMap;
use uuid::Uuid;

/// The phone's width: an iPhone's, never wider than the window.
const PHONE_W: f32 = 392.0;
/// Height of one Messages row.
const ROW_H: f32 = 64.0;
/// Height of the iPhone bottom tab bar.
const TAB_H: f32 = 56.0;

/// The phone's bottom tabs, iPhone-style.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PhoneTab {
    Home,
    /// .32: Nearby chat gets its own tab, never buried in Messages.
    Nearby,
    Contacts,
    #[default]
    Messages,
    Calls,
}

/// One voice call seen this session, for the Calls tab. Recorded from
/// the real call / invitation while the phone is drawn; a call nobody
/// made or received is never listed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RecentCall {
    /// The conversation it belongs to (the resident for a 1:1 call).
    pub conversation: Uuid,
    pub incoming: bool,
    pub at: std::time::SystemTime,
    /// Connected length in seconds, once it connected.
    pub secs: Option<u64>,
}

/// Note a call at the front of the recent list: the same conversation
/// and direction already at the front only gains its connected length
/// (the phone redraws every frame); anything else moves to the front,
/// one entry per conversation and direction, capped.
fn note_recent(recent: &mut Vec<RecentCall>, call: RecentCall) {
    if let Some(front) = recent.first_mut()
        && front.conversation == call.conversation
        && front.incoming == call.incoming
    {
        if call.secs.is_some() {
            front.secs = call.secs;
        }
        return;
    }
    recent.retain(|r| !(r.conversation == call.conversation && r.incoming == call.incoming));
    recent.insert(0, call);
    recent.truncate(30);
}

/// Contacts in order: online first, then by name; `filter` keeps only
/// names containing it (case-insensitive).
fn contact_rows(filter: &str, friends: &[(Uuid, bool)], name_of: impl Fn(&Uuid) -> String) -> Vec<(Uuid, bool, String)> {
    let filter = filter.trim().to_lowercase();
    let mut out: Vec<(Uuid, bool, String)> = friends
        .iter()
        .map(|(id, online)| (*id, *online, name_of(id)))
        .filter(|(_, _, name)| filter.is_empty() || name.to_lowercase().contains(&filter))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.to_lowercase().cmp(&b.2.to_lowercase())));
    out
}

/// One row of the phone's Messages list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    Nearby,
    Conversation(Uuid, usize),
}

/// The rows in order: Nearby, pinned conversations first (in pin
/// order), then the other open conversations. Only current messages:
/// a friend with no open conversation is never a row here (People
/// holds contacts and friends). `filter` keeps only conversations
/// whose name contains it (case-insensitive); Nearby stays only
/// while it is empty.
fn rows(filter: &str, pinned: &[Uuid], sessions: &[(Uuid, usize)], name_of: impl Fn(&Uuid) -> String) -> Vec<Row> {
    let filter = filter.trim().to_lowercase();
    let keeps = |name: &str| filter.is_empty() || name.to_lowercase().contains(&filter);
    // .32: Nearby is pinned separately above this list (and has
    // its own tab), so it is never a buried Messages row.
    let mut out = Vec::new();
    let mut placed: Vec<Uuid> = Vec::new();
    for id in pinned {
        if let Some((_, unread)) = sessions.iter().find(|(other, _)| other == id)
            && keeps(&name_of(id))
        {
            out.push(Row::Conversation(*id, *unread));
            placed.push(*id);
        }
    }
    for (id, unread) in sessions {
        if !placed.contains(id) && keeps(&name_of(id)) {
            out.push(Row::Conversation(*id, *unread));
            placed.push(*id);
        }
    }
    out
}

/// Draw the phone (`h` tall). In Phone mode (`handset`) it is the
/// whole window, edge to edge, with its own close / minimize in
/// its status bar; in Tab mode (Bubbles) it sits in the
/// Conversations window's body as before, window chrome and all.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    icons: &super::super::icons::Icons,
    emoji: &mut super::super::emoji::Emoji,
    pics: &HashMap<Uuid, egui::TextureHandle>,
    images: &HashMap<Uuid, egui::TextureHandle>,
    gestures: &crate::gestures::Manager,
    world: &mut World,
    st: &mut ChatUi,
    _contacts: &mut super::super::contacts::ContactsUi,
    _contacts_settings: &mut super::super::contacts::ContactsSettings,
    _show_contacts_tab: bool,
    _docked: bool,
    actions: &mut Vec<ConvAction>,
    h: f32,
    own_name: &str,
    handset: bool,
    close: &mut bool,
    minimize: &mut bool,
) {
    let avail = ui.available_rect_before_wrap();
    let width = if handset { avail.width() } else { PHONE_W.min(avail.width()) };
    let phone = egui::Rect::from_min_size(
        egui::pos2(avail.center().x - width * 0.5, avail.top()),
        egui::vec2(width, h.min(avail.height())),
    );
    // the handset: a black glass slab with a silver-blue rim, rounded
    // like a phone (content shape, not the theme's window radius)
    let rim = egui::CornerRadius::same(38); // theme-guard: content — iPhone handset shape
    // .32 iPhone 16 Pro Max: brushed titanium rim, layered
    ui.painter().rect_filled(phone.expand(4.0), rim, p.muted_dim.gamma_multiply(0.9));
    ui.painter().rect_filled(phone.expand(2.0), rim, p.muted.gamma_multiply(0.55));
    ui.painter().rect_filled(phone, rim, p.navy);
    ui.painter()
        .rect_stroke(phone, rim, egui::Stroke::new(2.0, p.muted_dim), egui::StrokeKind::Inside);
    let screen = phone.shrink(10.0);
    ui.painter().rect_filled(screen, egui::CornerRadius::same(30), p.panel); // theme-guard: content — iPhone screen shape
    // .29: her wallpaper behind the whole phone (home screen and
    // conversations alike), dimmed so text stays readable
    paint_wallpaper(ui.painter(), p, screen, st, images);
    // Dynamic Island
    let island = egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.top() + 16.0), egui::vec2(96.0, 24.0));
    ui.painter().rect_filled(island, egui::CornerRadius::same(12), p.navy); // theme-guard: content — Dynamic Island shape
    // status bar: SLT time left, signal dots right
    ui.painter().text(
        egui::pos2(screen.left() + 22.0, screen.top() + 16.0),
        egui::Align2::LEFT_CENTER,
        super::hhmm(std::time::SystemTime::now()),
        egui::FontId::proportional(12.5),
        p.ink,
    );
    // the handset's own close / minimize sit at the status bar's
    // right end, the signal and battery shifted left for them
    let shift = if handset { 56.0 } else { 0.0 };
    for i in 0..4 {
        let x = screen.right() - shift - 52.0 + i as f32 * 7.0;
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(x, screen.top() + 18.0 - i as f32 * 2.0),
                egui::vec2(4.0, 4.0 + i as f32 * 2.0),
            ),
            1.0,
            p.ink,
        );
    }
    ui.painter().rect_stroke(
        egui::Rect::from_min_size(
            egui::pos2(screen.right() - shift - 22.0, screen.top() + 11.0),
            egui::vec2(18.0, 10.0),
        ),
        3.0,
        egui::Stroke::new(1.0, p.muted),
        egui::StrokeKind::Inside,
    );
    ui.painter().rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(screen.right() - shift - 20.0, screen.top() + 13.0),
            egui::vec2(12.0, 6.0),
        ),
        2.0,
        p.success,
    );
    ui.painter().text(
        egui::pos2(screen.right() - shift - 66.0, screen.top() + 16.0),
        egui::Align2::RIGHT_CENTER,
        "5G",
        egui::FontId::proportional(11.0),
        p.ink,
    );
    // home indicator
    ui.painter().rect_filled(
        egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.bottom() - 5.0), egui::vec2(120.0, 4.0)),
        2.0,
        p.ink.gamma_multiply(0.7),
    );
    if handset {
        // side buttons on the bezel: power right, volume left
        for (x, y, len) in [
            (phone.right() - 4.0, phone.top() + 118.0, 46.0),
            (phone.right() - 4.0, phone.top() + 300.0, 34.0), // Camera Control
            (phone.left() + 1.0, phone.top() + 78.0, 18.0),   // Action button
            (phone.left() + 1.0, phone.top() + 104.0, 30.0),
            (phone.left() + 1.0, phone.top() + 140.0, 30.0),
        ] {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(3.0, len)),
                1.5,
                p.violet_light.gamma_multiply(0.55),
            );
        }
        // minimize and close, small circles in the status bar
        for (id, icon, tip, dx) in [
            ("phone_minimize", "minus", aurora_i18n::tr!("common-collapse"), 42.0),
            ("phone_close", "x", aurora_i18n::tr!("common-close"), 16.0),
        ] {
            let rect = egui::Rect::from_center_size(egui::pos2(screen.right() - dx, screen.top() + 16.0), egui::Vec2::splat(22.0));
            let resp = ui.interact(rect, egui::Id::unique(id), egui::Sense::click());
            ui.painter()
                .circle_filled(rect.center(), 11.0, if resp.hovered() { p.violet } else { p.raised });
            super::thread::paint_icon(ui.painter(), icon, rect.shrink(5.0), p.ink);
            if resp.on_hover_text(tip).clicked() {
                if id == "phone_close" {
                    *close = true;
                } else {
                    *minimize = true;
                }
            }
        }
    }
    // home indicator; tapping it goes to the Home screen, as on
    // an iPhone (the status-bar circle minimizes)
    ui.painter().rect_filled(
        egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.bottom() - 7.0), egui::vec2(120.0, 4.0)),
        2.0,
        p.muted,
    );
    if handset {
        let home = ui.interact(
            egui::Rect::from_min_max(
                egui::pos2(screen.left() + 40.0, screen.bottom() - 16.0),
                egui::pos2(screen.right() - 40.0, screen.bottom()),
            ),
            egui::Id::unique("phone_home_indicator"),
            egui::Sense::click(),
        );
        if home.on_hover_text(aurora_i18n::tr!("ui-chat-phone-home")).clicked() {
            st.phone_tab = PhoneTab::Home;
            st.phone_list = true;
            st.phone_app = None;
            st.phone_contacts = false;
            st.contacts = false;
        }
    }

    // the Calls tab's recents: the real invitation / call, noted once
    for invite in &world.calls.invites {
        note_recent(
            &mut st.phone_recent_calls,
            RecentCall {
                conversation: invite.conversation(),
                incoming: true,
                at: std::time::SystemTime::now(),
                secs: None,
            },
        );
    }
    if let Some(call) = &world.calls.active {
        note_recent(
            &mut st.phone_recent_calls,
            RecentCall {
                conversation: call.conversation(),
                incoming: call.incoming,
                at: std::time::SystemTime::now(),
                secs: call.connected_at.map(|t| t.elapsed().as_secs()),
            },
        );
    }
    // .29: the Home screen carries its own dock (Phone, Messages,
    // Browser, Marketplace) instead of the tab bar
    let home_screen = st.phone_list && st.phone_tab == PhoneTab::Home;
    let body = egui::Rect::from_min_max(
        egui::pos2(screen.left() + 8.0, screen.top() + 34.0),
        egui::pos2(screen.right() - 8.0, screen.bottom() - 16.0 - if home_screen { 0.0 } else { TAB_H }),
    );
    let tabs = egui::Rect::from_min_max(
        egui::pos2(screen.left() + 8.0, screen.bottom() - 16.0 - TAB_H),
        egui::pos2(screen.right() - 8.0, screen.bottom() - 16.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
        ui.set_clip_rect(body);
        if st.phone_list {
            match st.phone_tab {
                PhoneTab::Home => home(ui, p, pics, world, st, actions, images),
                PhoneTab::Nearby => {
                    // its own tab: straight into the nearby thread
                    st.phone_list = false;
                    st.select_tab(None);
                }
                PhoneTab::Contacts => contacts(ui, p, pics, world, st, actions),
                PhoneTab::Messages => list(ui, p, pics, world, st, actions),
                PhoneTab::Calls => calls(ui, p, pics, world, st, actions),
            }
        } else {
            // back chevron to the Messages list, like iPhone
            let back = ui.interact(
                egui::Rect::from_min_size(body.min, egui::vec2(76.0, 30.0)),
                egui::Id::unique("phone_back"),
                egui::Sense::click(),
            );
            super::thread::paint_icon(
                ui.painter(),
                "chevron-left",
                egui::Rect::from_min_size(body.min + egui::vec2(2.0, 4.0), egui::Vec2::splat(22.0)),
                p.violet_light,
            );
            ui.painter().text(
                body.min + egui::vec2(26.0, 15.0),
                egui::Align2::LEFT_CENTER,
                aurora_i18n::tr!("ui-chat-phone-messages"),
                egui::FontId::proportional(14.0),
                p.violet_light,
            );
            if back.clicked() {
                st.phone_list = true;
                st.phone_contacts = false;
                st.contacts = false;
            }
            ui.add_space(32.0);
            let _ = images;
            let inner_h = (body.height() - 32.0).max(120.0);
            super::classic_pane(ui, p, icons, emoji, pics, gestures, world, st, actions, inner_h, own_name);
        }
    });
    if !home_screen {
        tab_bar(ui, p, world, st, tabs);
    }
}

/// .29 wallpaper: a preset DREAMZ pattern drawn in the phone, or
/// her own texture (`texture:<uuid>`, wanted through the chat's
/// image cache like a group insignia).
fn paint_wallpaper(painter: &egui::Painter, p: &Palette, rect: egui::Rect, st: &mut ChatUi, images: &HashMap<Uuid, egui::TextureHandle>) {
    let clip = painter.with_clip_rect(rect);
    if let Some(id) = st
        .phone_wallpaper
        .strip_prefix("texture:")
        .and_then(|t| Uuid::parse_str(t.trim()).ok())
    {
        st.wanted_images.insert(id);
        if let Some(tex) = images.get(&id) {
            clip.image(
                tex.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE, // theme-guard: content — her own wallpaper picture
            );
            clip.rect_filled(rect, egui::CornerRadius::same(30), p.navy.gamma_multiply(0.45)); // theme-guard: content — iPhone screen shape
            return;
        }
    }
    paint_preset(&clip, p, rect, &st.phone_wallpaper);
}

/// One preset wallpaper pattern, deterministic so it never
/// shimmers between frames.
fn paint_preset(painter: &egui::Painter, p: &Palette, rect: egui::Rect, preset: &str) {
    let (base, accent) = match preset {
        "purple" => (p.indigo, p.violet_light),
        "diamonds" => (p.navy, p.teal),
        "butterflies" => (p.indigo, p.rose),
        _ => (p.navy, p.violet_light), // roses
    };
    painter.rect_filled(rect, egui::CornerRadius::same(30), base.gamma_multiply(0.85)); // theme-guard: content — iPhone screen shape
    // soft diagonal bands
    for i in 0..5 {
        let y = rect.top() + rect.height() * (i as f32 / 5.0);
        painter.line_segment(
            [egui::pos2(rect.left(), y + 60.0), egui::pos2(rect.right(), y - 40.0)],
            egui::Stroke::new(26.0, accent.gamma_multiply(0.10)),
        );
    }
    // scattered motifs on a jittered grid
    let cols = 4;
    let rows = 7;
    for i in 0..cols * rows {
        let h = (i as u32).wrapping_mul(2654435761);
        let jx = ((h >> 8) % 40) as f32 / 40.0 - 0.5;
        let jy = ((h >> 16) % 40) as f32 / 40.0 - 0.5;
        let c = egui::pos2(
            rect.left() + rect.width() * ((i % cols) as f32 + 0.5 + jx * 0.7) / cols as f32,
            rect.top() + rect.height() * ((i / cols) as f32 + 0.5 + jy * 0.7) / rows as f32,
        );
        let r = 9.0 + (h % 7) as f32;
        match preset {
            "diamonds" => {
                let pts = vec![
                    c + egui::vec2(0.0, -r),
                    c + egui::vec2(r * 0.7, 0.0),
                    c + egui::vec2(0.0, r),
                    c + egui::vec2(-r * 0.7, 0.0),
                ];
                painter.add(egui::Shape::convex_polygon(
                    pts,
                    accent.gamma_multiply(0.35),
                    egui::Stroke::new(1.0, p.ink.gamma_multiply(0.5)),
                ));
            }
            "butterflies" => {
                for side in [-1.0f32, 1.0] {
                    painter.circle_filled(c + egui::vec2(side * r * 0.55, -r * 0.3), r * 0.55, accent.gamma_multiply(0.40));
                    painter.circle_filled(
                        c + egui::vec2(side * r * 0.45, r * 0.35),
                        r * 0.42,
                        p.violet_light.gamma_multiply(0.40),
                    );
                }
                painter.line_segment(
                    [c + egui::vec2(0.0, -r * 0.7), c + egui::vec2(0.0, r * 0.7)],
                    egui::Stroke::new(2.0, p.ink.gamma_multiply(0.6)),
                );
            }
            "purple" => {
                // sparkle star
                for (dx, dy) in [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] {
                    painter.line_segment(
                        [c, c + egui::vec2(dx * r, dy * r)],
                        egui::Stroke::new(1.6, accent.gamma_multiply(0.65)),
                    );
                }
                painter.circle_filled(c, 2.2, p.ink.gamma_multiply(0.8));
            }
            _ => {
                // a blue rose: layered petals
                for k in 0..5 {
                    let a = k as f32 * std::f32::consts::TAU / 5.0;
                    painter.circle_filled(
                        c + egui::vec2(a.cos() * r * 0.45, a.sin() * r * 0.45),
                        r * 0.52,
                        accent.gamma_multiply(0.38),
                    );
                }
                painter.circle_filled(c, r * 0.34, p.teal.gamma_multiply(0.55));
            }
        }
    }
    // readability veil over the pattern
    painter.rect_filled(rect, egui::CornerRadius::same(30), p.navy.gamma_multiply(0.35)); // theme-guard: content — iPhone screen shape
}

/// .29 long-press pin/unpin on a pinned bubble or a Messages row
/// (right-click opens the same menu): held about half a second.
fn long_press_pin(ui: &egui::Ui, st: &mut ChatUi, resp: &egui::Response, id: Uuid, actions: &mut Vec<ConvAction>) {
    let now = ui.input(|i| i.time);
    if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()) {
        match st.pin_press {
            Some((held, since, fired)) if held == id => {
                if !fired && now - since > 0.55 {
                    st.pin_press = Some((id, since, true));
                    actions.push(ConvAction::TogglePin(id));
                }
            }
            _ => st.pin_press = Some((id, now, false)),
        }
    } else if matches!(st.pin_press, Some((held, _, _)) if held == id) {
        st.pin_press = None;
    }
}

/// The iPhone bottom tab bar: Contacts, Messages, Calls, always in
/// sight inside the phone. The lit tab is the one shown; Messages
/// carries the unread count, Calls a dot while a call rings or runs.
fn tab_bar(ui: &mut egui::Ui, p: &Palette, world: &World, st: &mut ChatUi, rect: egui::Rect) {
    ui.painter()
        .hline(rect.left()..=rect.right(), rect.top() + 0.5, egui::Stroke::new(0.5, p.raised));
    let unread: usize = world.social.ims.iter().map(|s| s.unread).sum::<usize>() + world.chat_badge;
    let ringing = !world.calls.invites.is_empty() || world.calls.active.is_some();
    let tabs = [
        (PhoneTab::Home, "home-filled", aurora_i18n::tr!("ui-chat-phone-home"), 0usize),
        (PhoneTab::Nearby, "users", aurora_i18n::tr!("common-nearby-chat"), world.chat_badge),
        (PhoneTab::Contacts, "users", aurora_i18n::tr!("common-contacts"), 0usize),
        (
            PhoneTab::Messages,
            "message-circle-filled",
            aurora_i18n::tr!("ui-chat-phone-messages"),
            unread,
        ),
        (
            PhoneTab::Calls,
            "phone-filled",
            aurora_i18n::tr!("ui-chat-phone-calls"),
            usize::from(ringing),
        ),
    ];
    let w = rect.width() / tabs.len() as f32;
    for (i, (tab, icon, label, badge)) in tabs.into_iter().enumerate() {
        let cell = egui::Rect::from_min_size(egui::pos2(rect.left() + w * i as f32, rect.top()), egui::vec2(w, rect.height()));
        let resp = ui.interact(cell, egui::Id::unique(("phone_tab", i)), egui::Sense::click());
        let lit = st.phone_list && st.phone_tab == tab;
        let color = if lit { p.violet_light } else { p.muted };
        super::thread::paint_icon(
            ui.painter(),
            icon,
            egui::Rect::from_center_size(egui::pos2(cell.center().x, cell.top() + 20.0), egui::Vec2::splat(24.0)),
            color,
        );
        ui.painter().text(
            egui::pos2(cell.center().x, cell.top() + 42.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(11.5),
            color,
        );
        if badge > 0 {
            let at = egui::pos2(cell.center().x + 16.0, cell.top() + 12.0);
            ui.painter().circle_filled(at, 9.0, p.violet);
            ui.painter().text(
                at,
                egui::Align2::CENTER_CENTER,
                badge.min(99).to_string(),
                egui::FontId::proportional(10.0),
                p.on_accent,
            );
        }
        if resp.clicked() {
            st.phone_tab = tab;
            if tab == PhoneTab::Nearby {
                st.phone_list = false;
                st.select_tab(None);
            } else {
                st.phone_list = true;
            }
            st.phone_contacts = tab == PhoneTab::Contacts;
            st.contacts = false;
        }
    }
}

/// Open a resident's thread inside the phone (Messages tab lit).
fn open_thread(st: &mut ChatUi, actions: &mut Vec<ConvAction>, id: Uuid) {
    st.phone_tab = PhoneTab::Messages;
    st.phone_list = false;
    st.phone_contacts = false;
    st.select_tab(Some(id));
    actions.push(ConvAction::OpenIm(id));
}

/// What tapping a home-screen app does.
#[derive(Clone, Copy)]
enum Tap {
    Tab(PhoneTab),
    App(PhoneApp),
    Panic,
}

/// One home-screen app: icon, label key, tile colour, badge, tap.
struct HomeApp {
    icon: &'static str,
    label: &'static str,
    color: egui::Color32,
    badge: usize,
    tap: Tap,
}

/// .32 outfit weather: SL has no weather feed, so this reads the
/// time of day and suggests a look — honest, not a forecast.
fn weather_now() -> (String, String) {
    let t = super::hhmm(std::time::SystemTime::now());
    let hour: u32 = t.get(..2).and_then(|h| h.parse().ok()).unwrap_or(12);
    let (cond, tip) = match hour {
        5..=8 => ("ui-chat-phone-weather-sunrise", "ui-chat-phone-weather-tip-light"),
        9..=16 => ("ui-chat-phone-weather-sunny", "ui-chat-phone-weather-tip-sunny"),
        17..=19 => ("ui-chat-phone-weather-sunset", "ui-chat-phone-weather-tip-golden"),
        _ => ("ui-chat-phone-weather-night", "ui-chat-phone-weather-tip-night"),
    };
    (aurora_i18n::text(cond).to_string(), aurora_i18n::text(tip).to_string())
}

/// The Home screen (.29, Kela: "like an actual iPhone"): wallpaper,
/// a 4-wide app grid over two swipeable pages, page dots, and a
/// dock (Phone, Messages, Browser, Marketplace). Screens that can
/// live in the phone do (Calendar, Clock, Wallet, Notes, Health,
/// FaceTime, Wallpaper); the rest hand off clearly to the
/// viewer's own window, the phone staying open behind it.
fn home(
    ui: &mut egui::Ui,
    p: &Palette,
    pics: &HashMap<Uuid, egui::TextureHandle>,
    world: &mut World,
    st: &mut ChatUi,
    actions: &mut Vec<ConvAction>,
    images: &HashMap<Uuid, egui::TextureHandle>,
) {
    if let Some(app) = st.phone_app {
        app_screen(ui, p, pics, world, st, actions, app, images);
        return;
    }
    let unread: usize = world.social.ims.iter().map(|s| s.unread).sum::<usize>() + world.chat_badge;
    let ringing = usize::from(!world.calls.invites.is_empty() || world.calls.active.is_some());
    let mail = world.notifications.groups_unread();
    let pages: [Vec<HomeApp>; 2] = [
        vec![
            HomeApp {
                icon: "message-circle-filled",
                label: "ui-chat-phone-messages",
                color: p.success,
                badge: unread,
                tap: Tap::Tab(PhoneTab::Messages),
            },
            HomeApp {
                icon: "phone-filled",
                label: "ui-chat-phone-calls",
                color: p.success,
                badge: ringing,
                tap: Tap::Tab(PhoneTab::Calls),
            },
            HomeApp {
                icon: "video",
                label: "ui-chat-phone-facetime",
                color: p.teal,
                badge: 0,
                tap: Tap::App(PhoneApp::FaceTime),
            },
            HomeApp {
                icon: "calendar-filled",
                label: "ui-chat-phone-calendar",
                color: p.rose,
                badge: 0,
                tap: Tap::App(PhoneApp::Calendar),
            },
            HomeApp {
                icon: "photo",
                label: "ui-chat-phone-photos",
                color: p.amber,
                badge: 0,
                tap: Tap::App(PhoneApp::Photos),
            },
            HomeApp {
                icon: "camera-filled",
                label: "ui-chat-phone-camera",
                color: p.muted,
                badge: 0,
                tap: Tap::App(PhoneApp::Camera),
            },
            HomeApp {
                icon: "clock-filled",
                label: "ui-chat-phone-clock",
                color: p.navy,
                badge: 0,
                tap: Tap::App(PhoneApp::Clock),
            },
            HomeApp {
                icon: "wallet",
                label: "ui-chat-phone-wallet",
                color: p.indigo,
                badge: 0,
                tap: Tap::App(PhoneApp::Wallet),
            },
            HomeApp {
                icon: "map-pin",
                label: "ui-chat-phone-map",
                color: p.teal,
                badge: 0,
                tap: Tap::App(PhoneApp::Map),
            },
            HomeApp {
                icon: "heart",
                label: "ui-chat-phone-health",
                color: p.rose,
                badge: 0,
                tap: Tap::App(PhoneApp::Health),
            },
            HomeApp {
                icon: "notes",
                label: "ui-chat-phone-notes",
                color: p.amber,
                badge: 0,
                tap: Tap::App(PhoneApp::Notes),
            },
            HomeApp {
                icon: "mail",
                label: "ui-chat-phone-mail",
                color: p.violet,
                badge: mail,
                tap: Tap::App(PhoneApp::Mail),
            },
        ],
        vec![
            HomeApp {
                icon: "shopping-cart",
                label: "ui-chat-phone-marketplace",
                color: p.violet,
                badge: 0,
                tap: Tap::App(PhoneApp::Marketplace),
            },
            HomeApp {
                icon: "globe",
                label: "ui-chat-phone-browser",
                color: p.teal,
                badge: 0,
                tap: Tap::App(PhoneApp::Browser),
            },
            HomeApp {
                icon: "shirt",
                label: "ui-chat-phone-closet",
                color: p.rose,
                badge: 0,
                tap: Tap::App(PhoneApp::Closet),
            },
            HomeApp {
                icon: "backpack",
                label: "ui-chat-phone-inventory",
                color: p.indigo,
                badge: 0,
                tap: Tap::App(PhoneApp::Inventory),
            },
            HomeApp {
                icon: "radar",
                label: "ui-chat-phone-radar",
                color: p.success,
                badge: 0,
                tap: Tap::App(PhoneApp::Radar),
            },
            HomeApp {
                icon: "users",
                label: "common-contacts",
                color: p.muted,
                badge: 0,
                tap: Tap::Tab(PhoneTab::Contacts),
            },
            HomeApp {
                icon: "settings-filled",
                label: "ui-chat-phone-settings",
                color: p.muted,
                badge: 0,
                tap: Tap::App(PhoneApp::Settings),
            },
            HomeApp {
                icon: "flower-filled",
                label: "ui-chat-phone-wallpaper",
                color: p.violet,
                badge: 0,
                tap: Tap::App(PhoneApp::Wallpaper),
            },
            HomeApp {
                icon: "sun-filled",
                label: "ui-chat-phone-weather",
                color: p.teal,
                badge: 0,
                tap: Tap::App(PhoneApp::Weather),
            },
            HomeApp {
                icon: "microphone-filled",
                label: "ui-chat-phone-voice-notes",
                color: p.rose,
                badge: 0,
                tap: Tap::App(PhoneApp::VoiceNotes),
            },
            HomeApp {
                icon: "player-play-filled",
                label: "ui-chat-phone-watch-party",
                color: p.indigo,
                badge: 0,
                tap: Tap::App(PhoneApp::WatchParty),
            },
            HomeApp {
                icon: "alert-triangle-filled",
                label: "ui-chat-phone-panic",
                color: p.danger,
                badge: 0,
                tap: Tap::Panic,
            },
        ],
    ];
    let dock = [
        HomeApp {
            icon: "phone-filled",
            label: "ui-chat-phone-calls",
            color: p.success,
            badge: ringing,
            tap: Tap::Tab(PhoneTab::Calls),
        },
        HomeApp {
            icon: "message-circle-filled",
            label: "ui-chat-phone-messages",
            color: p.success,
            badge: unread,
            tap: Tap::Tab(PhoneTab::Messages),
        },
        HomeApp {
            icon: "globe",
            label: "ui-chat-phone-browser",
            color: p.teal,
            badge: 0,
            tap: Tap::App(PhoneApp::Browser),
        },
        HomeApp {
            icon: "shopping-cart",
            label: "ui-chat-phone-marketplace",
            color: p.violet,
            badge: 0,
            tap: Tap::App(PhoneApp::Marketplace),
        },
    ];
    st.phone_home_page = st.phone_home_page.min(1);
    let area = ui.available_rect_before_wrap();
    // swipe left/right anywhere on the wallpaper changes page
    let swipe = ui.interact(area, egui::Id::unique("phone_home_swipe"), egui::Sense::drag());
    if swipe.drag_stopped() {
        let dx = swipe.drag_delta().x;
        if dx < -40.0 {
            st.phone_home_page = 1;
        } else if dx > 40.0 {
            st.phone_home_page = 0;
        }
    }
    let mut tapped: Option<Tap> = None;
    let cell_w = (area.width() / 4.0).max(56.0);
    // .32 Weather widget (tap opens Weather / outfit tip)
    let widget = egui::Rect::from_min_max(
        egui::pos2(area.left() + 8.0, area.top() + 8.0),
        egui::pos2(area.right() - 8.0, area.top() + 78.0),
    );
    let wresp = ui.interact(widget, egui::Id::unique("phone_weather_widget"), egui::Sense::click());
    ui.painter().rect_filled(widget, egui::CornerRadius::same(20), p.teal.gamma_multiply(0.35)); // theme-guard: content — weather widget
    let (cond, tip) = weather_now();
    ui.painter().text(widget.min + egui::vec2(14.0, 18.0), egui::Align2::LEFT_CENTER,
        if st.phone_region.is_empty() { aurora_i18n::tr!("ui-chat-phone-weather").to_string() } else { st.phone_region.clone() },
        egui::FontId::proportional(15.0), p.ink);
    ui.painter().text(widget.min + egui::vec2(14.0, 42.0), egui::Align2::LEFT_CENTER,
        format!("{cond} · {tip}"), egui::FontId::proportional(12.5), p.ink);
    if wresp.clicked() { st.phone_app = Some(PhoneApp::Weather); }
    let grid_top = area.top() + 92.0;
    for (i, app) in pages[st.phone_home_page].iter().enumerate() {
        let cell = egui::Rect::from_min_size(
            egui::pos2(area.left() + cell_w * (i % 4) as f32, grid_top + 92.0 * (i / 4) as f32),
            egui::vec2(cell_w, 92.0),
        );
        if app_tile(ui, p, cell, app) {
            tapped = Some(app.tap);
        }
    }
    // page dots
    let dots_y = area.bottom() - 104.0;
    for page in 0..2 {
        let c = egui::pos2(area.center().x + (page as f32 - 0.5) * 18.0, dots_y);
        let resp = ui.interact(
            egui::Rect::from_center_size(c, egui::Vec2::splat(16.0)),
            egui::Id::unique(("phone_home_dot", page)),
            egui::Sense::click(),
        );
        ui.painter().circle_filled(
            c,
            if st.phone_home_page == page { 4.0 } else { 3.0 },
            if st.phone_home_page == page { p.ink } else { p.muted },
        );
        if resp.clicked() {
            st.phone_home_page = page;
        }
    }
    // the dock: a frosted bar with the four everyday apps
    let dock_rect = egui::Rect::from_min_max(
        egui::pos2(area.left() + 4.0, area.bottom() - 92.0),
        egui::pos2(area.right() - 4.0, area.bottom() - 6.0),
    );
    ui.painter()
        .rect_filled(dock_rect, egui::CornerRadius::same(24), p.panel.gamma_multiply(0.55)); // theme-guard: content — iPhone dock
    for (i, app) in dock.iter().enumerate() {
        let cell = egui::Rect::from_min_size(
            egui::pos2(dock_rect.left() + cell_w * i as f32, dock_rect.top() + 4.0),
            egui::vec2(cell_w, 80.0),
        );
        if app_tile(ui, p, cell, app) {
            tapped = Some(app.tap);
        }
    }
    if let Some(tap) = tapped {
        match tap {
            Tap::Panic => actions.push(ConvAction::PhonePanic),
            Tap::App(app) => st.phone_app = Some(app),
            Tap::Tab(tab) => {
                st.phone_tab = tab;
                if tab == PhoneTab::Nearby {
                    st.phone_list = false;
                    st.select_tab(None);
                } else {
                    st.phone_list = true;
                }
                st.phone_contacts = tab == PhoneTab::Contacts;
                st.contacts = false;
            }
        }
    }
}

/// One iPhone-style app tile: rounded square icon, label under,
/// red-style badge (DREAMZ violet) at its corner. True when tapped.
fn app_tile(ui: &mut egui::Ui, p: &Palette, cell: egui::Rect, app: &HomeApp) -> bool {
    let resp = ui.interact(
        cell,
        egui::Id::unique(("phone_app_tile", app.label, cell.min.x as i32, cell.min.y as i32)),
        egui::Sense::click(),
    );
    let tile = egui::Rect::from_center_size(egui::pos2(cell.center().x, cell.top() + 30.0), egui::Vec2::splat(56.0));
    let fill = if resp.hovered() || resp.is_pointer_button_down_on() {
        app.color.gamma_multiply(0.75)
    } else {
        app.color.gamma_multiply(0.55)
    };
    ui.painter().rect_filled(tile, egui::CornerRadius::same(15), fill); // theme-guard: content — iPhone app tile
    ui.painter().rect_stroke(
        tile,
        egui::CornerRadius::same(15), // theme-guard: content — iPhone app tile
        egui::Stroke::new(1.0, p.ink.gamma_multiply(0.35)),
        egui::StrokeKind::Inside,
    );
    super::thread::paint_icon(ui.painter(), app.icon, tile.shrink(14.0), p.ink);
    ui.painter().text(
        egui::pos2(cell.center().x, cell.top() + 72.0),
        egui::Align2::CENTER_CENTER,
        aurora_i18n::text(app.label),
        egui::FontId::proportional(11.5),
        p.ink,
    );
    if app.badge > 0 {
        let at = egui::pos2(tile.right() - 2.0, tile.top() + 2.0);
        ui.painter().circle_filled(at, 10.0, p.danger);
        ui.painter().text(
            at,
            egui::Align2::CENTER_CENTER,
            app.badge.min(99).to_string(),
            egui::FontId::proportional(10.5),
            p.on_accent,
        );
    }
    resp.clicked()
}

/// L$ with thousands separators, as the balance shows it.
fn lindens(amount: i32) -> String {
    let sign = if amount < 0 { "-" } else { "" };
    let digits = amount.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{sign}L$ {out}")
}

/// The places visited this session, newest first, for Maps and
/// Calendar: tapping one teleports back to it.
fn history_rows(ui: &mut egui::Ui, p: &Palette, world: &World, actions: &mut Vec<ConvAction>) {
    let session = world.tp_history.session();
    if session.items.is_empty() {
        ui.label(
            egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-no-history"))
                .size(13.0)
                .color(p.muted),
        );
        return;
    }
    for (i, entry) in session.items.iter().enumerate().rev().take(20) {
        let (_, month, day, ..) = crate::ui::land::slt_parts(entry.at);
        let label = format!("{}  ·  {month}/{day}", entry.title());
        if ui.add_sized([ui.available_width(), 34.0], egui::Button::new(label)).clicked() {
            actions.push(ConvAction::PhoneTeleportHistory(i));
        }
        ui.add_space(4.0);
    }
}

/// One app's screen inside the phone.
#[allow(clippy::too_many_arguments)]
fn app_screen(
    ui: &mut egui::Ui,
    p: &Palette,
    pics: &HashMap<Uuid, egui::TextureHandle>,
    world: &mut World,
    st: &mut ChatUi,
    actions: &mut Vec<ConvAction>,
    app: PhoneApp,
    images: &HashMap<Uuid, egui::TextureHandle>,
) {
    let (title, icon) = match app {
        PhoneApp::Map => (aurora_i18n::tr!("ui-chat-phone-map"), "map-pin"),
        PhoneApp::Marketplace => (aurora_i18n::tr!("ui-chat-phone-marketplace"), "shopping-cart"),
        PhoneApp::Browser => (aurora_i18n::tr!("ui-chat-phone-browser"), "globe"),
        PhoneApp::FaceTime => (aurora_i18n::tr!("ui-chat-phone-facetime"), "video"),
        PhoneApp::Calendar => (aurora_i18n::tr!("ui-chat-phone-calendar"), "calendar-filled"),
        PhoneApp::Photos => (aurora_i18n::tr!("ui-chat-phone-photos"), "photo"),
        PhoneApp::Camera => (aurora_i18n::tr!("ui-chat-phone-camera"), "camera-filled"),
        PhoneApp::Clock => (aurora_i18n::tr!("ui-chat-phone-clock"), "clock-filled"),
        PhoneApp::Wallet => (aurora_i18n::tr!("ui-chat-phone-wallet"), "wallet"),
        PhoneApp::Health => (aurora_i18n::tr!("ui-chat-phone-health"), "heart"),
        PhoneApp::Notes => (aurora_i18n::tr!("ui-chat-phone-notes"), "notes"),
        PhoneApp::Settings => (aurora_i18n::tr!("ui-chat-phone-settings"), "settings-filled"),
        PhoneApp::Mail => (aurora_i18n::tr!("ui-chat-phone-mail"), "mail"),
        PhoneApp::Closet => (aurora_i18n::tr!("ui-chat-phone-closet"), "shirt"),
        PhoneApp::Inventory => (aurora_i18n::tr!("ui-chat-phone-inventory"), "backpack"),
        PhoneApp::Radar => (aurora_i18n::tr!("ui-chat-phone-radar"), "radar"),
        PhoneApp::Wallpaper => (aurora_i18n::tr!("ui-chat-phone-wallpaper"), "flower-filled"),
        PhoneApp::Weather => (aurora_i18n::tr!("ui-chat-phone-weather"), "sun-filled"),
        PhoneApp::WatchParty => (aurora_i18n::tr!("ui-chat-phone-watch-party"), "player-play-filled"),
        PhoneApp::VoiceNotes => (aurora_i18n::tr!("ui-chat-phone-voice-notes"), "microphone-filled"),
    };
    if ui.button(format!("< {}", aurora_i18n::tr!("ui-chat-phone-home"))).clicked() {
        st.phone_app = None;
        st.phone_note_open = None;
        return;
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let (tile, _) = ui.allocate_exact_size(egui::Vec2::splat(44.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(tile, egui::CornerRadius::same(12), p.violet.gamma_multiply(0.4)); // theme-guard: content — iPhone app tile
        super::thread::paint_icon(ui.painter(), icon, tile.shrink(10.0), p.ink);
        ui.label(egui::RichText::new(title).size(24.0).strong().color(p.ink));
    });
    ui.add_space(10.0);
    let height = ui.available_height();
    egui::ScrollArea::vertical()
        .id_salt(("phone_app", title.to_string()))
        .max_height(height)
        .animated(false)
        .show(ui, |ui| match app {
            PhoneApp::Map => {
                let region = world.region_name();
                let pos = world.agent.position;
                ui.label(
                    egui::RichText::new(if region.is_empty() {
                        "—".to_owned()
                    } else {
                        format!("{region}  ({:.0}, {:.0}, {:.0})", pos.x, pos.y, pos.z)
                    })
                    .size(15.0)
                    .color(p.ink),
                );
                ui.add_space(8.0);
                if ui.button(aurora_i18n::tr!("ui-chat-phone-open-map")).clicked() {
                    actions.push(ConvAction::PhoneApp(PhoneApp::Map, None));
                }
                ui.add_space(6.0);
                if ui.button(aurora_i18n::tr!("ui-chat-phone-places")).clicked() {
                    actions.push(ConvAction::PhoneApp(PhoneApp::Map, Some("places".to_owned())));
                }
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-history"))
                        .size(14.0)
                        .strong()
                        .color(p.ink),
                );
                ui.add_space(6.0);
                history_rows(ui, p, world, actions);
            }
            PhoneApp::Marketplace => {
                ui.add(
                    egui::TextEdit::singleline(&mut st.phone_market_text)
                        .hint_text(aurora_i18n::tr!("common-search"))
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-marketplace-note"))
                        .size(12.5)
                        .color(p.muted),
                );
                ui.add_space(10.0);
                if ui.button(aurora_i18n::tr!("ui-chat-phone-marketplace")).clicked() {
                    let q = st.phone_market_text.trim().to_owned();
                    actions.push(ConvAction::PhoneApp(PhoneApp::Marketplace, (!q.is_empty()).then_some(q)));
                }
            }
            PhoneApp::Browser => {
                ui.add(
                    egui::TextEdit::singleline(&mut st.phone_browser_text)
                        .hint_text("secondlife.com")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-browser-note"))
                        .size(12.5)
                        .color(p.muted),
                );
                ui.add_space(10.0);
                if ui.button(aurora_i18n::tr!("ui-chat-phone-browser")).clicked() {
                    let q = st.phone_browser_text.trim().to_owned();
                    actions.push(ConvAction::PhoneApp(PhoneApp::Browser, (!q.is_empty()).then_some(q)));
                }
            }
            PhoneApp::FaceTime => {
                // DREAMZ FaceTime (.32): avatar selfie + voice in the
                // phone. Honest: Second Life has no video calls and
                // nothing is streamed -- the voice call is real SL
                // voice, the selfie camera frames your own avatar, and
                // a friend on DREAMZ sees their own selfie the same way.
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-facetime-note"))
                        .size(13.5)
                        .color(p.muted),
                );
                ui.add_space(12.0);
                if let Some(call) = &world.calls.active {
                    // in a call: their picture big, timer, controls
                    let conversation = call.conversation();
                    let name = sidebar::tab_title(world, &conversation);
                    let secs = call.connected_at.map(|t| t.elapsed().as_secs());
                    let sub = match secs {
                        Some(s) => aurora_i18n::tr!("ui-call-connected", time = super::call::duration(s)),
                        None if call.incoming => aurora_i18n::tr!("ui-call-connecting").to_owned(),
                        None => aurora_i18n::tr!("ui-call-calling").to_owned(),
                    };
                    st.wanted_pics.insert(conversation);
                    ui.vertical_centered(|ui| {
                        let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(120.0), egui::Sense::hover());
                        super::super::widgets::avatar_disc(ui, p, rect, pics.get(&conversation), &name, false);
                        if call.members.iter().any(|m| m.id == conversation && m.speaking) {
                            ui.painter().circle_stroke(rect.center(), 62.0, egui::Stroke::new(3.0, p.success));
                        }
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new(&name).size(20.0).strong().color(p.ink));
                        ui.label(egui::RichText::new(sub).size(13.5).color(p.muted));
                    });
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui.add_sized([ui.available_width() / 3.0 - 6.0, 44.0], egui::Button::new(aurora_i18n::tr!("ui-chat-phone-facetime-mute"))).clicked() {
                            actions.push(ConvAction::ToggleMic);
                        }
                        if ui.add_sized([ui.available_width() / 2.0 - 6.0, 44.0], egui::Button::new(aurora_i18n::tr!("ui-chat-phone-facetime-selfie"))).clicked() {
                            actions.push(ConvAction::PhoneApp(PhoneApp::FaceTime, None));
                        }
                        if ui.add_sized([ui.available_width(), 44.0], egui::Button::new(aurora_i18n::tr!("ui-call-hang-up"))).clicked() {
                            actions.push(ConvAction::HangUp);
                        }
                    });
                } else if let Some(invite) = world.calls.invites.first() {
                    // ringing: answer into FaceTime (voice + selfie)
                    let conversation = invite.conversation();
                    let session = invite.invite.session;
                    let name = if invite.invite.from_name.is_empty() {
                        world.social.name_in(crate::world::names::NameScope::Roster, &invite.invite.from)
                    } else {
                        invite.invite.from_name.clone()
                    };
                    st.wanted_pics.insert(conversation);
                    ui.vertical_centered(|ui| {
                        let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(120.0), egui::Sense::hover());
                        super::super::widgets::avatar_disc(ui, p, rect, pics.get(&conversation), &name, false);
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new(&name).size(20.0).strong().color(p.ink));
                        ui.label(egui::RichText::new(aurora_i18n::tr!("ui-call-calls-you", name = name.as_str())).size(13.5).color(p.muted));
                    });
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui.add_sized([ui.available_width() / 2.0 - 6.0, 44.0], egui::Button::new(aurora_i18n::tr!("ui-call-answer"))).clicked() {
                            actions.push(ConvAction::AnswerCall { session, answer: crate::world::calls::InviteAnswer::Accept });
                            actions.push(ConvAction::PhoneApp(PhoneApp::FaceTime, None));
                        }
                        if ui.add_sized([ui.available_width(), 44.0], egui::Button::new(aurora_i18n::tr!("ui-notifications-decline"))).clicked() {
                            actions.push(ConvAction::AnswerCall { session, answer: crate::world::calls::InviteAnswer::Decline });
                        }
                    });
                } else {
                    // pick an online friend: voice call + selfie together
                    if ui
                        .add_sized(
                            [ui.available_width(), 42.0],
                            egui::Button::new(aurora_i18n::tr!("ui-chat-phone-facetime-selfie")),
                        )
                        .clicked()
                    {
                        actions.push(ConvAction::PhoneApp(PhoneApp::FaceTime, None));
                    }
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-facetime-pick"))
                            .size(14.0)
                            .strong()
                            .color(p.ink),
                    );
                    ui.add_space(6.0);
                    let mut friends: Vec<(Uuid, String)> = world
                        .social
                        .friends
                        .iter()
                        .filter(|f| f.online)
                        .map(|f| (f.id, world.social.name_in(crate::world::names::NameScope::Roster, &f.id)))
                        .collect();
                    friends.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
                    if friends.is_empty() {
                        ui.label(
                            egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-facetime-none"))
                                .size(13.5)
                                .color(p.muted),
                        );
                    }
                    for (id, name) in friends.into_iter().take(40) {
                        st.wanted_pics.insert(id);
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(40.0), egui::Sense::hover());
                            super::super::widgets::avatar_disc(ui, p, rect, pics.get(&id), &name, false);
                            ui.label(egui::RichText::new(&name).size(15.0).color(p.ink));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button(aurora_i18n::tr!("ui-chat-phone-facetime")).clicked() {
                                    actions.push(ConvAction::Call(id));
                                    actions.push(ConvAction::PhoneApp(PhoneApp::FaceTime, None));
                                }
                            });
                        });
                        ui.add_space(6.0);
                    }
                }
            }
            PhoneApp::Calendar => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                let (year, month, day, wday, ..) = crate::ui::land::slt_parts(now);
                ui.label(
                    egui::RichText::new(format!("{} {year}", crate::ui::land::months()[month - 1]))
                        .size(17.0)
                        .strong()
                        .color(p.ink),
                );
                ui.add_space(6.0);
                let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
                let days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1];
                let first_wday = (wday + 7 - ((day - 1) % 7) as usize) % 7;
                let cell = (ui.available_width() / 7.0).max(30.0);
                for (i, name) in crate::ui::land::weekdays().iter().enumerate() {
                    let _ = i;
                    let _ = name;
                }
                let mut d = 1i64;
                for row in 0..6 {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for col in 0..7 {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(cell, 34.0), egui::Sense::hover());
                            if row * 7 + col >= first_wday && d <= days {
                                if d == day {
                                    ui.painter().circle_filled(rect.center(), 14.0, p.violet);
                                }
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    d.to_string(),
                                    egui::FontId::proportional(13.5),
                                    if d == day { p.on_accent } else { p.ink },
                                );
                                d += 1;
                            }
                        }
                    });
                    if d > days {
                        break;
                    }
                }
                ui.add_space(12.0);
                if ui.button(aurora_i18n::tr!("ui-chat-phone-events")).clicked() {
                    actions.push(ConvAction::PhoneApp(PhoneApp::Calendar, None));
                }
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-history"))
                        .size(14.0)
                        .strong()
                        .color(p.ink),
                );
                ui.add_space(6.0);
                history_rows(ui, p, world, actions);
            }
            PhoneApp::Photos | PhoneApp::Camera => {
                ui.label(
                    egui::RichText::new(if app == PhoneApp::Photos {
                        aurora_i18n::tr!("ui-chat-phone-photos-note")
                    } else {
                        aurora_i18n::tr!("ui-chat-phone-camera-note")
                    })
                    .size(13.5)
                    .color(p.muted),
                );
                ui.add_space(12.0);
                if app == PhoneApp::Camera {
                    let mut lag = st.phone_extras.lag_free_photo;
                    if ui.checkbox(&mut lag, aurora_i18n::tr!("ui-chat-phone-lag-free-photo")).changed() {
                        st.phone_extras.lag_free_photo = lag;
                        actions.push(ConvAction::PhoneExtras(st.phone_extras));
                    }
                    ui.label(egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-lag-free-note")).size(12.0).color(p.muted));
                    ui.add_space(8.0);
                }
                if ui.add_sized([ui.available_width(), 42.0], egui::Button::new(title)).clicked() {
                    actions.push(ConvAction::PhoneApp(app, None));
                }
            }
            PhoneApp::Clock => {
                let [slt, central, eastern] = crate::ui::bars::clock::tip_values(crate::settings::SystemIsland::default());
                for (label, value) in [
                    (aurora_i18n::tr!("ui-bars-tip-slt"), slt),
                    (aurora_i18n::tr!("ui-bars-clock-central"), central),
                    (aurora_i18n::tr!("ui-bars-clock-eastern"), eastern),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(label).size(15.0).color(p.muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(value).size(20.0).strong().color(p.ink));
                        });
                    });
                    ui.add_space(10.0);
                }
            }
            PhoneApp::Wallet => {
                // the black tap-to-pay card, balance only here:
                // paying always asks first, never by itself
                let (card, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 120.0), egui::Sense::hover());
                ui.painter().rect_filled(card, egui::CornerRadius::same(18), p.navy); // theme-guard: content — wallet card
                ui.painter().rect_stroke(
                    card,
                    egui::CornerRadius::same(18),
                    egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.6)),
                    egui::StrokeKind::Inside,
                ); // theme-guard: content — wallet card
                super::thread::paint_icon(
                    ui.painter(),
                    "diamond-filled",
                    egui::Rect::from_min_size(card.min + egui::vec2(16.0, 14.0), egui::Vec2::splat(26.0)),
                    p.violet_light,
                );
                ui.painter().text(
                    card.min + egui::vec2(50.0, 27.0),
                    egui::Align2::LEFT_CENTER,
                    aurora_i18n::tr!("ui-chat-dreamz-pay"),
                    egui::FontId::proportional(16.0),
                    p.ink,
                );
                ui.painter().text(
                    card.min + egui::vec2(16.0, 62.0),
                    egui::Align2::LEFT_CENTER,
                    aurora_i18n::tr!("ui-chat-phone-balance"),
                    egui::FontId::proportional(12.5),
                    p.muted,
                );
                ui.painter().text(
                    card.min + egui::vec2(16.0, 92.0),
                    egui::Align2::LEFT_CENTER,
                    world.balance.map(lindens).unwrap_or_else(|| "—".to_owned()),
                    egui::FontId::proportional(28.0),
                    p.ink,
                );
                ui.add_space(12.0);
                // Send / Request start by choosing the person;
                // the $ button in their conversation does the rest
                ui.horizontal(|ui| {
                    let half = (ui.available_width() - 8.0) / 2.0;
                    if ui
                        .add_sized([half, 42.0], egui::Button::new(aurora_i18n::tr!("ui-chat-money-send")))
                        .clicked()
                    {
                        st.phone_app = None;
                        st.phone_tab = PhoneTab::Contacts;
                        st.phone_list = true;
                        st.phone_contacts = true;
                    }
                    if ui
                        .add_sized([half, 42.0], egui::Button::new(aurora_i18n::tr!("ui-chat-money-request")))
                        .clicked()
                    {
                        st.phone_app = None;
                        st.phone_tab = PhoneTab::Contacts;
                        st.phone_list = true;
                        st.phone_contacts = true;
                        st.pay_request_mode = true;
                    }
                });
                ui.add_space(8.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 42.0],
                        egui::Button::new(aurora_i18n::tr!("ui-chat-phone-transactions")),
                    )
                    .clicked()
                {
                    actions.push(ConvAction::PhoneApp(PhoneApp::Wallet, None));
                }
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-recent-transactions"))
                        .size(14.0)
                        .strong()
                        .color(p.ink),
                );
                ui.add_space(6.0);
                let recent: Vec<(bool, i32, String)> = world
                    .payments
                    .recent()
                    .take(8)
                    .map(|v| (v.sent, v.amount, world.social.display_name_of(&v.other)))
                    .collect();
                if recent.is_empty() {
                    ui.label(
                        egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-no-transactions"))
                            .size(12.5)
                            .color(p.muted),
                    );
                }
                for (sent, amount, name) in recent {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(if sent {
                                aurora_i18n::tr!("ui-chat-money-sent")
                            } else {
                                aurora_i18n::tr!("ui-chat-money-received")
                            })
                            .size(13.0)
                            .color(p.muted),
                        );
                        ui.label(egui::RichText::new(name).size(13.5).color(p.ink));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("{}{}", if sent { "-" } else { "+" }, lindens(amount)))
                                    .size(13.5)
                                    .strong()
                                    .color(if sent { p.ink } else { p.success }),
                            );
                        });
                    });
                    ui.add_space(6.0);
                }
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-wallet-note"))
                        .size(12.5)
                        .color(p.muted),
                );
            }
            PhoneApp::Health => {
                let (fps, ping, draw, memory) = st.phone_perf;
                let rows = [
                    (aurora_i18n::tr!("ui-chat-phone-health-fps"), format!("{fps:.0}")),
                    (aurora_i18n::tr!("ui-chat-phone-health-ping"), format!("{ping:.0} ms")),
                    (
                        aurora_i18n::tr!("ui-chat-phone-health-sim"),
                        world.sim_fps.map(|f| format!("{f:.0}")).unwrap_or_else(|| "—".to_owned()),
                    ),
                    (aurora_i18n::tr!("ui-chat-phone-health-draw"), format!("{draw:.0} m")),
                    (aurora_i18n::tr!("ui-chat-phone-health-memory"), format!("{memory:.0} MB")),
                    (aurora_i18n::tr!("ui-chat-phone-health-region"), world.region_name()),
                ];
                for (label, value) in rows {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(label).size(14.5).color(p.muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(value).size(15.5).strong().color(p.ink));
                        });
                    });
                    ui.add_space(10.0);
                }
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-health-note"))
                        .size(12.5)
                        .color(p.muted),
                );
            }
            PhoneApp::Notes => notes_screen(ui, p, st, actions),
            PhoneApp::Settings => {
                if ui
                    .add_sized(
                        [ui.available_width(), 42.0],
                        egui::Button::new(aurora_i18n::tr!("ui-chat-phone-open-settings")),
                    )
                    .clicked()
                {
                    actions.push(ConvAction::PhoneApp(PhoneApp::Settings, None));
                }
                ui.add_space(8.0);
                if ui.add_sized([ui.available_width(), 42.0], egui::Button::new(aurora_i18n::tr!("ui-context-clear-rlva"))).clicked() {
                    actions.push(ConvAction::PhoneClearRlva);
                }
                ui.label(egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-clear-rlva-note")).size(12.0).color(p.muted));
                ui.add_space(8.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 42.0],
                        egui::Button::new(aurora_i18n::tr!("ui-chat-phone-wallpaper")),
                    )
                    .clicked()
                {
                    st.phone_app = Some(PhoneApp::Wallpaper);
                }
            }
            PhoneApp::Mail => {
                let unread = world.notifications.groups_unread();
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-mail-unread", count = unread.to_string()))
                        .size(15.0)
                        .color(p.ink),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-mail-note"))
                        .size(12.5)
                        .color(p.muted),
                );
                ui.add_space(12.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 42.0],
                        egui::Button::new(aurora_i18n::tr!("ui-chat-phone-open-mail")),
                    )
                    .clicked()
                {
                    actions.push(ConvAction::PhoneApp(PhoneApp::Mail, None));
                }
            }
            PhoneApp::Closet | PhoneApp::Inventory | PhoneApp::Radar => {
                if app == PhoneApp::Closet {
                    let mut auto = st.phone_extras.auto_outfit;
                    if ui.checkbox(&mut auto, aurora_i18n::tr!("ui-chat-phone-auto-outfit")).changed() {
                        st.phone_extras.auto_outfit = auto;
                        actions.push(ConvAction::PhoneExtras(st.phone_extras));
                    }
                    ui.label(egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-auto-outfit-note")).size(12.0).color(p.muted));
                    ui.add_space(8.0);
                }
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-handoff-note"))
                        .size(13.5)
                        .color(p.muted),
                );
                ui.add_space(12.0);
                if ui.add_sized([ui.available_width(), 42.0], egui::Button::new(title)).clicked() {
                    actions.push(ConvAction::PhoneApp(app, None));
                }
            }
            PhoneApp::Weather => {
                let (cond, tip) = weather_now();
                ui.label(egui::RichText::new(if st.phone_region.is_empty() { "Second Life".to_owned() } else { st.phone_region.clone() }).size(20.0).strong().color(p.ink));
                ui.label(egui::RichText::new(cond).size(16.0).color(p.ink));
                ui.add_space(8.0);
                ui.label(egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-weather-outfit", tip = tip)).size(14.0).color(p.muted));
                ui.add_space(8.0);
                ui.label(egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-weather-note")).size(12.0).color(p.muted));
                ui.add_space(12.0);
                if ui.add_sized([ui.available_width(), 42.0], egui::Button::new(aurora_i18n::tr!("ui-chat-phone-closet"))).clicked() {
                    st.phone_app = Some(PhoneApp::Closet);
                }
            }
            PhoneApp::WatchParty => {
                ui.label(egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-watch-note")).size(13.0).color(p.muted));
                ui.add_space(8.0);
                ui.add(egui::TextEdit::singleline(&mut st.phone_watch_text).hint_text("https://…").desired_width(ui.available_width()));
                ui.add_space(8.0);
                if ui.add_sized([ui.available_width(), 42.0], egui::Button::new(aurora_i18n::tr!("ui-chat-phone-watch-invite"))).clicked()
                    && !st.phone_watch_text.trim().is_empty() {
                    actions.push(ConvAction::PhoneWatchParty(st.phone_watch_text.trim().to_owned()));
                }
            }
            PhoneApp::VoiceNotes => {
                ui.label(egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-voice-note")).size(13.0).color(p.muted));
                ui.add_space(8.0);
                let mut friends: Vec<(Uuid, String)> = world.social.friends.iter()
                    .filter(|fr| fr.online)
                    .map(|fr| (fr.id, sidebar::tab_title(world, &fr.id)))
                    .collect();
                friends.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
                if friends.is_empty() {
                    ui.label(egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-facetime-none")).size(13.0).color(p.muted));
                }
                for (id, name) in friends.into_iter().take(40) {
                    let recording = st.phone_voice_recording == Some(id);
                    let label = if recording {
                        format!("⏹ {} · {name}", aurora_i18n::tr!("ui-chat-phone-voice-stop"))
                    } else {
                        format!("🎤 {name}")
                    };
                    if ui.add_sized([ui.available_width(), 40.0], egui::Button::new(label)).clicked() {
                        actions.push(ConvAction::PhoneVoiceNote(id));
                    }
                    ui.add_space(4.0);
                }
            }
            PhoneApp::Wallpaper => wallpaper_screen(ui, p, st, actions, images),
        });
}

/// Notes: her own notes on this computer, plus inventory
/// notecards through the Inventory window.
fn notes_screen(ui: &mut egui::Ui, p: &Palette, st: &mut ChatUi, actions: &mut Vec<ConvAction>) {
    if let Some(open) = st.phone_note_open.filter(|i| *i < st.phone_notes.len()) {
        let note = &mut st.phone_notes[open];
        ui.add(
            egui::TextEdit::singleline(&mut note.title)
                .hint_text(aurora_i18n::tr!("ui-chat-phone-note-title"))
                .desired_width(f32::INFINITY),
        );
        ui.add_space(8.0);
        ui.add(
            egui::TextEdit::multiline(&mut note.body)
                .hint_text(aurora_i18n::tr!("ui-chat-phone-note-body"))
                .desired_width(f32::INFINITY)
                .desired_rows(10),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button(aurora_i18n::tr!("common-save")).clicked() {
                st.phone_notes[open].updated = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                actions.push(ConvAction::PhoneNotes(st.phone_notes.clone()));
                st.phone_note_open = None;
            }
            if ui.button(aurora_i18n::tr!("common-delete")).clicked() {
                st.phone_notes.remove(open);
                actions.push(ConvAction::PhoneNotes(st.phone_notes.clone()));
                st.phone_note_open = None;
            }
            if ui.button(aurora_i18n::tr!("common-back")).clicked() {
                st.phone_note_open = None;
            }
        });
        return;
    }
    if ui
        .add_sized(
            [ui.available_width(), 40.0],
            egui::Button::new(aurora_i18n::tr!("ui-chat-phone-new-note")),
        )
        .clicked()
    {
        st.phone_notes.insert(0, crate::settings::DreamzPhoneNote::default());
        st.phone_note_open = Some(0);
    }
    ui.add_space(10.0);
    if st.phone_notes.is_empty() {
        ui.label(
            egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-no-notes"))
                .size(13.5)
                .color(p.muted),
        );
    }
    let titles: Vec<String> = st
        .phone_notes
        .iter()
        .map(|n| {
            if n.title.trim().is_empty() {
                n.body.lines().next().unwrap_or("").to_owned()
            } else {
                n.title.clone()
            }
        })
        .collect();
    for (i, title) in titles.into_iter().enumerate() {
        let label = if title.trim().is_empty() {
            aurora_i18n::tr!("ui-chat-phone-untitled-note").to_owned()
        } else {
            title
        };
        if ui.add_sized([ui.available_width(), 40.0], egui::Button::new(label)).clicked() {
            st.phone_note_open = Some(i);
        }
        ui.add_space(6.0);
    }
    ui.add_space(10.0);
    if ui.button(aurora_i18n::tr!("ui-chat-phone-notecards")).clicked() {
        actions.push(ConvAction::PhoneApp(PhoneApp::Notes, Some("inventory".to_owned())));
    }
}

/// Wallpaper picker: DREAMZ presets with live previews, or her
/// own texture by UUID (a picture of herself).
fn wallpaper_screen(
    ui: &mut egui::Ui,
    p: &Palette,
    st: &mut ChatUi,
    actions: &mut Vec<ConvAction>,
    images: &HashMap<Uuid, egui::TextureHandle>,
) {
    let presets = [
        ("roses", "ui-chat-phone-wallpaper-roses"),
        ("diamonds", "ui-chat-phone-wallpaper-diamonds"),
        ("butterflies", "ui-chat-phone-wallpaper-butterflies"),
        ("purple", "ui-chat-phone-wallpaper-purple"),
    ];
    let cell_w = (ui.available_width() / 2.0).max(80.0);
    for row in presets.chunks(2) {
        ui.horizontal(|ui| {
            for (name, label) in row {
                let (cell, resp) = ui.allocate_exact_size(egui::vec2(cell_w, 150.0), egui::Sense::click());
                let preview = egui::Rect::from_center_size(egui::pos2(cell.center().x, cell.top() + 58.0), egui::vec2(64.0, 112.0));
                paint_preset(&ui.painter().with_clip_rect(preview), p, preview, name);
                if st.phone_wallpaper == *name {
                    ui.painter().rect_stroke(
                        preview.expand(2.0),
                        egui::CornerRadius::same(10), // theme-guard: content — wallpaper preview
                        egui::Stroke::new(2.5, p.violet_light),
                        egui::StrokeKind::Outside,
                    );
                }
                ui.painter().text(
                    egui::pos2(cell.center().x, cell.top() + 132.0),
                    egui::Align2::CENTER_CENTER,
                    aurora_i18n::text(label),
                    egui::FontId::proportional(12.5),
                    p.ink,
                );
                if resp.clicked() {
                    st.phone_wallpaper = (*name).to_owned();
                    actions.push(ConvAction::PhoneWallpaper(st.phone_wallpaper.clone()));
                }
            }
        });
        ui.add_space(6.0);
    }
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-wallpaper-own"))
            .size(14.0)
            .strong()
            .color(p.ink),
    );
    ui.add_space(6.0);
    ui.add(
        egui::TextEdit::singleline(&mut st.phone_wallpaper_text)
            .hint_text(aurora_i18n::tr!("ui-chat-phone-wallpaper-uuid"))
            .desired_width(f32::INFINITY),
    );
    ui.add_space(6.0);
    let valid = Uuid::parse_str(st.phone_wallpaper_text.trim()).is_ok();
    if ui
        .add_enabled(valid, egui::Button::new(aurora_i18n::tr!("ui-chat-phone-wallpaper-apply")))
        .clicked()
    {
        st.phone_wallpaper = format!("texture:{}", st.phone_wallpaper_text.trim());
        actions.push(ConvAction::PhoneWallpaper(st.phone_wallpaper.clone()));
    }
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-wallpaper-note"))
            .size(12.5)
            .color(p.muted),
    );
    let _ = images;
}

/// The Contacts tab: every friend, online first, searchable; the row
/// opens the thread, its buttons message or voice-call.
fn contacts(
    ui: &mut egui::Ui,
    p: &Palette,
    pics: &HashMap<Uuid, egui::TextureHandle>,
    world: &mut World,
    st: &mut ChatUi,
    actions: &mut Vec<ConvAction>,
) {
    ui.label(
        egui::RichText::new(aurora_i18n::tr!("common-contacts"))
            .size(26.0)
            .strong()
            .color(p.ink),
    );
    ui.add_space(4.0);
    ui.add(
        egui::TextEdit::singleline(&mut st.phone_contact_search)
            .hint_text(aurora_i18n::tr!("common-search"))
            .desired_width(f32::INFINITY),
    );
    ui.add_space(6.0);
    // DREAMZ .27: add a friend from Contacts too (the resident
    // picker of People's friends tab), not only from a conversation
    if ui
        .add_sized(
            [ui.available_width(), 36.0],
            egui::Button::new(aurora_i18n::tr!("people-friends-add")),
        )
        .clicked()
    {
        actions.push(ConvAction::People(crate::ui::people::PeopleAction::PickFriend));
    }
    ui.add_space(6.0);
    // .24 lag: naming and sorting every friend every frame (and
    // wanting every picture) made the phone heavy; the rows are
    // rebuilt only when the friends or the search change, and
    // only the rows on screen are drawn below
    let sig = world.social.friends.iter().fold(world.social.friends.len() as u64, |a, f| {
        a.wrapping_mul(1099511628211) ^ f.id.as_u128() as u64 ^ u64::from(f.online)
    });
    let filter = st.phone_contact_search.clone();
    let stale = st.phone_contacts_cache.as_ref().is_none_or(|(f, s, _)| *f != filter || *s != sig);
    if stale {
        let friends: Vec<(Uuid, bool)> = world.social.friends.iter().map(|f| (f.id, f.online)).collect();
        let rows = contact_rows(&filter, &friends, |id| {
            world.social.name_in(crate::world::names::NameScope::Roster, id)
        });
        st.phone_contacts_cache = Some((filter, sig, rows));
    }
    let rows = st.phone_contacts_cache.as_ref().map(|(_, _, r)| r.clone()).unwrap_or_default();
    if rows.is_empty() {
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-no-contacts"))
                .size(13.5)
                .color(p.muted),
        );
        return;
    }
    let height = ui.available_height();
    egui::ScrollArea::vertical()
        .id_salt("phone_contacts")
        .max_height(height)
        .animated(false)
        .show_rows(ui, ROW_H, rows.len(), |ui, range| {
            for (id, online, name) in rows[range].iter().cloned() {
                st.wanted_pics.insert(id);
                let status = presence::of(world, &id);
                let sub = if online {
                    aurora_i18n::tr!("ui-chat-phone-online")
                } else {
                    aurora_i18n::tr!("common-offline")
                };
                let pic = Some((pics.get(&id), name.as_str(), status));
                let act = action_entry(ui, p, pic, &name, sub, online);
                match act {
                    RowAct::Open | RowAct::Message => open_thread(st, actions, id),
                    RowAct::Call => actions.push(ConvAction::Call(id)),
                    RowAct::None => {}
                }
            }
        });
}

/// The Calls tab: a ringing invitation to answer, the call in
/// progress, then this session's voice calls, newest first.
fn calls(
    ui: &mut egui::Ui,
    p: &Palette,
    pics: &HashMap<Uuid, egui::TextureHandle>,
    world: &mut World,
    st: &mut ChatUi,
    actions: &mut Vec<ConvAction>,
) {
    ui.label(
        egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-calls"))
            .size(26.0)
            .strong()
            .color(p.ink),
    );
    ui.add_space(6.0);
    let height = ui.available_height();
    egui::ScrollArea::vertical()
        .id_salt("phone_calls")
        .max_height(height)
        .animated(false)
        .show(ui, |ui| {
            // ringing: answer or decline right here
            let invites: Vec<(Uuid, Uuid, String)> = world
                .calls
                .invites
                .iter()
                .map(|inv| {
                    let name = if inv.invite.from_name.is_empty() {
                        world.social.name_in(crate::world::names::NameScope::Roster, &inv.invite.from)
                    } else {
                        inv.invite.from_name.clone()
                    };
                    (inv.conversation(), inv.invite.session, name)
                })
                .collect();
            for (conversation, session, name) in invites {
                st.wanted_pics.insert(conversation);
                let status = presence::of(world, &conversation);
                let pic = Some((pics.get(&conversation), name.as_str(), status));
                let sub = aurora_i18n::tr!("ui-call-calls-you", name = name.as_str());
                if entry(ui, p, pic, &name, &sub, 1, None).0 {
                    open_thread(st, actions, conversation);
                }
                ui.horizontal(|ui| {
                    if ui.button(aurora_i18n::tr!("ui-call-answer")).clicked() {
                        actions.push(ConvAction::AnswerCall {
                            session,
                            answer: crate::world::calls::InviteAnswer::Accept,
                        });
                    }
                    if ui.button(aurora_i18n::tr!("ui-notifications-decline")).clicked() {
                        actions.push(ConvAction::AnswerCall {
                            session,
                            answer: crate::world::calls::InviteAnswer::Decline,
                        });
                    }
                });
                ui.add_space(6.0);
            }
            // the call in progress
            if let Some(call) = &world.calls.active {
                let conversation = call.conversation();
                let name = sidebar::tab_title(world, &conversation);
                let secs = call.connected_at.map(|t| t.elapsed().as_secs());
                let sub = match secs {
                    Some(s) => aurora_i18n::tr!("ui-call-connected", time = super::call::duration(s)),
                    None if call.incoming => aurora_i18n::tr!("ui-call-connecting").to_owned(),
                    None => aurora_i18n::tr!("ui-call-calling").to_owned(),
                };
                st.wanted_pics.insert(conversation);
                let status = presence::of(world, &conversation);
                let pic = Some((pics.get(&conversation), name.as_str(), status));
                if entry(ui, p, pic, &name, &sub, 0, None).0 {
                    open_thread(st, actions, conversation);
                }
                if ui.button(aurora_i18n::tr!("ui-call-hang-up")).clicked() {
                    actions.push(ConvAction::HangUp);
                }
                ui.add_space(6.0);
            }
            ui.label(
                egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-recent"))
                    .size(13.0)
                    .strong()
                    .color(p.muted),
            );
            ui.add_space(4.0);
            if st.phone_recent_calls.is_empty() {
                ui.label(
                    egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-no-recent-calls"))
                        .size(13.5)
                        .color(p.muted),
                );
                return;
            }
            let recent = st.phone_recent_calls.clone();
            for call in recent {
                let name = sidebar::tab_title(world, &call.conversation);
                let dir = if call.incoming {
                    aurora_i18n::tr!("ui-chat-phone-incoming")
                } else {
                    aurora_i18n::tr!("ui-chat-phone-outgoing")
                };
                let mut sub = format!("{dir} · {}", super::hhmm(call.at));
                if let Some(s) = call.secs {
                    sub.push_str(&format!(" · {}", super::call::duration(s)));
                }
                st.wanted_pics.insert(call.conversation);
                let status = presence::of(world, &call.conversation);
                let pic = Some((pics.get(&call.conversation), name.as_str(), status));
                match action_entry(ui, p, pic, &name, &sub, true) {
                    RowAct::Open | RowAct::Message => open_thread(st, actions, call.conversation),
                    RowAct::Call => actions.push(ConvAction::Call(call.conversation)),
                    RowAct::None => {}
                }
            }
        });
}

/// What a Contacts / Calls row asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowAct {
    None,
    Open,
    Message,
    Call,
}

/// Diameter of a Contacts / Calls row's round message / call button.
const ACTION_BTN: f32 = 36.0;
/// Gap between those two buttons.
const ACTION_GAP: f32 = 8.0;

/// The two button cells of a Contacts / Calls row, message then call,
/// flush to the row's right edge with an 8-point margin. The row's
/// name and status get only the room left of these cells, so the
/// buttons never sit on top of the text (Kela: "a call button and
/// message button over the contacts in the phone which looks weird").
fn action_cells(rect: egui::Rect) -> [egui::Rect; 2] {
    let call = egui::Rect::from_center_size(
        egui::pos2(rect.right() - 8.0 - ACTION_BTN * 0.5, rect.center().y),
        egui::Vec2::splat(ACTION_BTN),
    );
    let message = call.translate(egui::vec2(-(ACTION_BTN + ACTION_GAP), 0.0));
    [message, call]
}

/// A row with message and voice-call buttons at its right; the call
/// button is dimmed (and dead) while `callable` is false.
fn action_entry(
    ui: &mut egui::Ui,
    p: &Palette,
    pic: Option<(Option<&egui::TextureHandle>, &str, presence::Status)>,
    name: &str,
    preview: &str,
    callable: bool,
) -> RowAct {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, ROW_H), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, egui::CornerRadius::same(14), p.field); // theme-guard: content — iPhone row shape
    }
    let disc = egui::Rect::from_min_size(egui::pos2(rect.left() + 8.0, rect.center().y - 24.0), egui::Vec2::splat(48.0));
    if let Some((tex, who, status)) = pic {
        super::super::widgets::avatar_disc(ui, p, disc, tex, who, false);
        presence::paint_dot(ui.painter(), p, disc, status, p.panel);
    }
    // the buttons own the row's right end; the name and status are
    // elided into the room before them, never painted underneath
    let cells = action_cells(rect);
    let text_x = disc.right() + 12.0;
    let room = (cells[0].left() - 10.0 - text_x).max(0.0);
    super::super::widgets::paint_elided(
        ui,
        name,
        egui::pos2(text_x, rect.center().y - 11.0),
        room,
        egui::FontId::proportional(15.0),
        p.ink,
    );
    super::super::widgets::paint_elided(
        ui,
        preview,
        egui::pos2(text_x, rect.center().y + 12.0),
        room,
        egui::FontId::proportional(12.5),
        p.muted,
    );
    ui.painter()
        .hline(text_x..=rect.right() - 8.0, rect.bottom() - 0.5, egui::Stroke::new(0.5, p.raised));
    let mut act = if resp.clicked() { RowAct::Open } else { RowAct::None };
    for (i, (icon, is_call)) in [("message-circle-filled", false), ("phone-filled", true)].into_iter().enumerate() {
        let cell = cells[i];
        let btn = ui.interact(cell, egui::Id::unique(("phone_row_btn", name, i)), egui::Sense::click());
        let live = !is_call || callable;
        let fill = if !live {
            p.field
        } else if btn.hovered() {
            p.violet.gamma_multiply(0.45)
        } else {
            p.violet.gamma_multiply(0.30)
        };
        ui.painter().circle_filled(cell.center(), ACTION_BTN * 0.5 - 1.0, fill);
        super::thread::paint_icon(
            ui.painter(),
            icon,
            cell.shrink(9.0),
            if live { p.violet_light } else { p.muted_dim },
        );
        if btn.clicked() && live {
            act = if is_call { RowAct::Call } else { RowAct::Message };
        }
    }
    act
}

/// The Messages list: title, search, pinned people, then the rows.
#[allow(clippy::too_many_arguments)]
fn list(
    ui: &mut egui::Ui,
    p: &Palette,
    pics: &HashMap<Uuid, egui::TextureHandle>,
    world: &mut World,
    st: &mut ChatUi,
    actions: &mut Vec<ConvAction>,
) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-messages"))
                .size(26.0)
                .strong()
                .color(p.ink),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let compose = ui.interact(
                egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::splat(30.0)),
                egui::Id::unique("phone_compose"),
                egui::Sense::click(),
            );
            super::thread::paint_icon(ui.painter(), "edit", compose.rect.shrink(5.0), p.violet_light);
            if compose.clicked() {
                st.start_picker(super::Start::Im);
            }
        });
    });
    ui.add_space(4.0);
    ui.add(
        egui::TextEdit::singleline(&mut st.phone_search)
            .hint_text(aurora_i18n::tr!("common-search"))
            .desired_width(f32::INFINITY),
    );
    ui.add_space(6.0);

    let sessions: Vec<(Uuid, usize)> = st
        .reorder
        .sessions(world)
        .into_iter()
        .filter(|(id, _)| !st.popped.contains(Some(*id)))
        .collect();
    st.reorder.pin_first(&st.pinned.clone());
    // .29 pinned people across the top, iMessage-style: big round
    // bubbles, always there (even with no open conversation),
    // unread badge on the bubble, tap opens the conversation,
    // long-press or right-click pins/unpins. Kept in the
    // settings, so they survive relaunch.
    // .32: Nearby pinned separate at the very top of Messages,
    // always visible (search or not), never buried in the scroll
    {
        let unread = world.chat_badge;
        let (card, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 58.0), egui::Sense::click());
        ui.painter().rect_filled(card, egui::CornerRadius::same(16), p.violet.gamma_multiply(0.28)); // theme-guard: content — pinned Nearby card
        ui.painter().rect_stroke(card, egui::CornerRadius::same(16), egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.6)), egui::StrokeKind::Inside); // theme-guard: content — pinned Nearby card
        let disc = egui::Rect::from_min_size(egui::pos2(card.left() + 10.0, card.center().y - 20.0), egui::Vec2::splat(40.0));
        ui.painter().circle_filled(disc.center(), 20.0, p.violet.gamma_multiply(0.45));
        super::thread::paint_icon(ui.painter(), "users", disc.shrink(10.0), p.ink);
        ui.painter().text(egui::pos2(disc.right() + 12.0, card.center().y - 10.0), egui::Align2::LEFT_CENTER,
            aurora_i18n::tr!("common-nearby-chat"), egui::FontId::proportional(16.0), p.ink);
        ui.painter().text(egui::pos2(disc.right() + 12.0, card.center().y + 12.0), egui::Align2::LEFT_CENTER,
            aurora_i18n::tr!("ui-chat-phone-nearby-pinned"), egui::FontId::proportional(12.0), p.muted);
        if unread > 0 {
            let at = egui::pos2(card.right() - 22.0, card.center().y);
            ui.painter().circle_filled(at, 11.0, p.danger);
            ui.painter().text(at, egui::Align2::CENTER_CENTER, unread.min(99).to_string(), egui::FontId::proportional(11.0), p.on_accent);
        }
        if resp.clicked() {
            st.phone_tab = PhoneTab::Nearby;
            st.phone_list = false;
            st.select_tab(None);
        }
        ui.add_space(8.0);
    }
    let pinned: Vec<Uuid> = st.pinned.iter().copied().take(9).collect();
    if !pinned.is_empty() && st.phone_search.trim().is_empty() {
        egui::ScrollArea::horizontal()
            .id_salt("phone_pinned")
            .animated(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for id in &pinned {
                        let name = sidebar::tab_title(world, id);
                        if sidebar::kind(world, id) == sidebar::Kind::Private {
                            st.wanted_pics.insert(*id);
                        }
                        let unread = sessions.iter().find(|(other, _)| other == id).map(|(_, u)| *u).unwrap_or(0);
                        let (cell, resp) = ui.allocate_exact_size(egui::vec2(76.0, 92.0), egui::Sense::click());
                        let pic = egui::Rect::from_center_size(egui::pos2(cell.center().x, cell.top() + 32.0), egui::Vec2::splat(62.0));
                        super::super::widgets::avatar_disc(ui, p, pic, pics.get(id), &name, false);
                        if unread > 0 && st.selected != Some(*id) {
                            let at = egui::pos2(pic.right() - 4.0, pic.top() + 4.0);
                            ui.painter().circle_filled(at, 11.0, p.danger);
                            ui.painter().text(
                                at,
                                egui::Align2::CENTER_CENTER,
                                unread.min(99).to_string(),
                                egui::FontId::proportional(11.0),
                                p.on_accent,
                            );
                        }
                        ui.painter().text(
                            egui::pos2(cell.center().x, cell.top() + 76.0),
                            egui::Align2::CENTER_CENTER,
                            name.split_whitespace().next().unwrap_or(&name),
                            egui::FontId::proportional(11.5),
                            p.ink,
                        );
                        super::conv_menu::attach(&resp, p, world, actions, Some(*id), st.ringtones.get(id).copied());
                        long_press_pin(ui, st, &resp, *id, actions);
                        if resp.clicked() {
                            open_thread(st, actions, *id);
                        }
                    }
                });
            });
        ui.add_space(4.0);
    }

    let filter = st.phone_search.clone();
    let pinned_all = st.pinned.clone();
    let list_rows = rows(&filter, &pinned_all, &sessions, |id| sidebar::tab_title(world, id));
    let no_current = sessions.is_empty() && filter.trim().is_empty();
    if no_current {
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-no-current-messages-tabs"))
                .size(13.5)
                .color(p.muted),
        );
        ui.add_space(6.0);
    }
    let height = ui.available_height();
    egui::ScrollArea::vertical()
        .id_salt("phone_messages")
        .max_height(height)
        .animated(false)
        .show(ui, |ui| {
            for row in list_rows {
                match row {
                    Row::Nearby => {
                        let unread = world.chat_badge;
                        if entry(ui, p, None, aurora_i18n::tr!("common-nearby-chat"), "", unread, Some("users")).0 {
                            st.phone_list = false;
                            st.select_tab(None);
                        }
                    }
                    Row::Conversation(id, unread) => {
                        let name = sidebar::tab_title(world, &id);
                        let kind = sidebar::kind(world, &id);
                        if kind == sidebar::Kind::Private {
                            st.wanted_pics.insert(id);
                        }
                        let status = presence::of(world, &id);
                        let (preview, _) = sidebar::sub_line(p, world, id, kind, status);
                        let shown_unread = if st.selected == Some(id) { 0 } else { unread };
                        let pic = (kind == sidebar::Kind::Private).then(|| (pics.get(&id), name.as_str(), status));
                        let (tapped, resp) = entry(ui, p, pic, &name, &preview, shown_unread, None);
                        // right-click / long-press: pin or unpin
                        super::conv_menu::attach(&resp, p, world, actions, Some(id), st.ringtones.get(&id).copied());
                        long_press_pin(ui, st, &resp, id, actions);
                        if tapped {
                            st.phone_list = false;
                            st.select_tab(Some(id));
                        }
                    }
                }
            }
        });
}

/// One Messages row: picture, name over preview, unread badge and a
/// chevron. True when tapped.
fn entry(
    ui: &mut egui::Ui,
    p: &Palette,
    pic: Option<(Option<&egui::TextureHandle>, &str, presence::Status)>,
    name: &str,
    preview: &str,
    unread: usize,
    glyph: Option<&str>,
) -> (bool, egui::Response) {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, ROW_H), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, egui::CornerRadius::same(14), p.field); // theme-guard: content — iPhone row shape
    }
    let disc = egui::Rect::from_min_size(egui::pos2(rect.left() + 8.0, rect.center().y - 24.0), egui::Vec2::splat(48.0));
    match (pic, glyph) {
        (Some((tex, who, status)), _) => {
            super::super::widgets::avatar_disc(ui, p, disc, tex, who, false);
            presence::paint_dot(ui.painter(), p, disc, status, p.panel);
        }
        (None, Some(icon)) => {
            ui.painter().circle_filled(disc.center(), 24.0, p.violet.gamma_multiply(0.30));
            super::thread::paint_icon(ui.painter(), icon, disc.shrink(13.0), p.violet_light);
        }
        (None, None) => {
            super::super::widgets::avatar_disc(ui, p, disc, None, name, false);
        }
    }
    // name and preview stop before the unread badge / chevron, the
    // same reserved right end as the Contacts buttons
    let text_x = disc.right() + 12.0;
    let limit = if unread > 0 { rect.right() - 47.0 } else { rect.right() - 24.0 };
    let room = (limit - text_x).max(0.0);
    super::super::widgets::paint_elided(
        ui,
        name,
        egui::pos2(text_x, rect.center().y - 11.0),
        room,
        egui::FontId::proportional(15.0),
        p.ink,
    );
    if !preview.is_empty() {
        super::super::widgets::paint_elided(
            ui,
            preview,
            egui::pos2(text_x, rect.center().y + 12.0),
            room,
            egui::FontId::proportional(12.5),
            p.muted,
        );
    }
    if unread > 0 {
        let badge = egui::pos2(rect.right() - 30.0, rect.center().y);
        ui.painter().circle_filled(badge, 11.0, p.violet);
        ui.painter().text(
            badge,
            egui::Align2::CENTER_CENTER,
            unread.min(99).to_string(),
            egui::FontId::proportional(11.0),
            p.on_accent,
        );
    }
    super::thread::paint_icon(
        ui.painter(),
        "chevron-right",
        egui::Rect::from_center_size(egui::pos2(rect.right() - 10.0, rect.center().y), egui::Vec2::splat(16.0)),
        p.muted_dim,
    );
    // hairline between rows, inset like iPhone's
    ui.painter().hline(
        disc.right() + 12.0..=rect.right() - 8.0,
        rect.bottom() - 0.5,
        egui::Stroke::new(0.5, p.raised),
    );
    (resp.clicked(), resp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn only_current_messages_pinned_first() {
        // a friend with no open conversation (id 4, id 5) is never a
        // row: People holds contacts and friends, Messages only the
        // current conversations
        let sessions = vec![(id(1), 0), (id(2), 3), (id(3), 0)];
        let names = |i: &Uuid| format!("N{}", i.as_u128());
        assert_eq!(
            rows("", &[id(3), id(4)], &sessions, names),
            vec![
                Row::Conversation(id(3), 0),
                Row::Conversation(id(1), 0),
                Row::Conversation(id(2), 3),
            ]
        );
        assert_eq!(rows("", &[], &[], names), Vec::<Row>::new());
    }

    #[test]
    fn contacts_online_first_then_name_and_search() {
        let friends = vec![(id(1), false), (id(2), true), (id(3), true)];
        let names = |i: &Uuid| match i.as_u128() {
            1 => "Ann".to_owned(),
            2 => "Zoe".to_owned(),
            _ => "Bea".to_owned(),
        };
        let rows = contact_rows("", &friends, names);
        assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), vec![id(3), id(2), id(1)]);
        assert_eq!(contact_rows("zo", &friends, names).len(), 1);
        assert!(contact_rows("nobody", &friends, names).is_empty());
    }

    #[test]
    fn recent_calls_newest_first_one_entry_each() {
        let at = std::time::SystemTime::now();
        let mk = |n: u128, incoming: bool, secs: Option<u64>| RecentCall {
            conversation: id(n),
            incoming,
            at,
            secs,
        };
        let mut recent = Vec::new();
        note_recent(&mut recent, mk(1, false, None));
        note_recent(&mut recent, mk(1, false, Some(75)));
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].secs, Some(75));
        note_recent(&mut recent, mk(2, true, None));
        note_recent(&mut recent, mk(1, false, Some(80)));
        assert_eq!(recent.iter().map(|r| r.conversation).collect::<Vec<_>>(), vec![id(1), id(2)]);
    }

    #[test]
    fn contact_buttons_sit_clear_of_the_text() {
        // a phone-width row: both buttons inside it, side by side
        // with a gap, flush right, and the text room (from after the
        // picture to 10 points before the first button) never
        // reaches under them
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(356.0, ROW_H));
        let [message, call] = action_cells(rect);
        assert!(rect.contains_rect(message) && rect.contains_rect(call));
        assert_eq!(call.right(), rect.right() - 8.0);
        assert_eq!(call.left() - message.right(), ACTION_GAP);
        assert_eq!(message.width(), ACTION_BTN);
        let text_x = 8.0 + 48.0 + 12.0;
        assert!(message.left() - 10.0 > text_x, "room for the name before the buttons");
    }

    #[test]
    fn search_filters_current_conversations_only() {
        let sessions = vec![(id(1), 0)];
        let names = |_: &Uuid| "Ann".to_owned();
        // a friend's name finds nothing here: no open conversation
        assert_eq!(rows("dee", &[], &sessions, names), Vec::<Row>::new());
        assert_eq!(rows("ann", &[], &sessions, names), vec![Row::Conversation(id(1), 0)]);
    }
}
