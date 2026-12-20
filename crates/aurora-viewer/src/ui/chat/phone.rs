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
    let mut out = Vec::new();
    if filter.is_empty() {
        out.push(Row::Nearby);
    }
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
    ui.painter().rect_filled(phone.expand(3.0), rim, p.violet.gamma_multiply(0.35));
    ui.painter().rect_filled(phone, rim, p.navy);
    ui.painter()
        .rect_stroke(phone, rim, egui::Stroke::new(2.0, p.muted_dim), egui::StrokeKind::Inside);
    let screen = phone.shrink(10.0);
    ui.painter().rect_filled(screen, egui::CornerRadius::same(30), p.panel); // theme-guard: content — iPhone screen shape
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
    if handset {
        // side buttons on the bezel: power right, volume left
        for (x, y, len) in [
            (phone.right() - 4.0, phone.top() + 118.0, 46.0),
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
    // home indicator; on the handset, tapping it puts the phone
    // away (minimized), as swiping home does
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
        if home.on_hover_text(aurora_i18n::tr!("common-collapse")).clicked() {
            *minimize = true;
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
    let body = egui::Rect::from_min_max(
        egui::pos2(screen.left() + 8.0, screen.top() + 34.0),
        egui::pos2(screen.right() - 8.0, screen.bottom() - 16.0 - TAB_H),
    );
    let tabs = egui::Rect::from_min_max(
        egui::pos2(screen.left() + 8.0, screen.bottom() - 16.0 - TAB_H),
        egui::pos2(screen.right() - 8.0, screen.bottom() - 16.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
        ui.set_clip_rect(body);
        if st.phone_list {
            match st.phone_tab {
                PhoneTab::Home => home(ui, p, world, st, actions),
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
    tab_bar(ui, p, world, st, tabs);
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
    let w = rect.width() / 4.0;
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
            st.phone_list = true;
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

/// The Home screen: iPhone-style apps -- Contacts, Messages and
/// Calls beside Map, Marketplace and Browser. The three viewer
/// apps open their own small screens in the phone first (where
/// she is, a search, an address), then hand off clearly to the
/// viewer's Map / Marketplace / Browser window, which is where
/// those pages can actually run; the phone stays open behind.
fn home(ui: &mut egui::Ui, p: &Palette, world: &mut World, st: &mut ChatUi, actions: &mut Vec<ConvAction>) {
    if let Some(app) = st.phone_app {
        app_screen(ui, p, world, st, actions, app);
        return;
    }
    ui.label(
        egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-home"))
            .size(26.0)
            .strong()
            .color(p.ink),
    );
    ui.add_space(10.0);
    let apps: [(&str, &str, PhoneTab, Option<PhoneApp>); 6] = [
        ("users", "common-contacts", PhoneTab::Contacts, None),
        ("message-circle-filled", "ui-chat-phone-messages", PhoneTab::Messages, None),
        ("phone-filled", "ui-chat-phone-calls", PhoneTab::Calls, None),
        ("map-pin", "ui-chat-phone-map", PhoneTab::Home, Some(PhoneApp::Map)),
        (
            "shopping-cart",
            "ui-chat-phone-marketplace",
            PhoneTab::Home,
            Some(PhoneApp::Marketplace),
        ),
        ("globe", "ui-chat-phone-browser", PhoneTab::Home, Some(PhoneApp::Browser)),
    ];
    let cell_w = (ui.available_width() / 3.0).max(64.0);
    for row in apps.chunks(3) {
        ui.horizontal(|ui| {
            for (icon, label, tab, app) in row {
                let (cell, resp) = ui.allocate_exact_size(egui::vec2(cell_w, 92.0), egui::Sense::click());
                let tile = egui::Rect::from_center_size(egui::pos2(cell.center().x, cell.top() + 30.0), egui::Vec2::splat(56.0));
                let fill = if resp.hovered() {
                    p.violet.gamma_multiply(0.55)
                } else {
                    p.violet.gamma_multiply(0.35)
                };
                ui.painter().rect_filled(tile, egui::CornerRadius::same(16), fill); // theme-guard: content — iPhone app tile
                ui.painter().rect_stroke(
                    tile,
                    egui::CornerRadius::same(16), // theme-guard: content — iPhone app tile
                    egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.6)),
                    egui::StrokeKind::Inside,
                );
                super::thread::paint_icon(ui.painter(), icon, tile.shrink(14.0), p.ink);
                ui.painter().text(
                    egui::pos2(cell.center().x, cell.top() + 72.0),
                    egui::Align2::CENTER_CENTER,
                    aurora_i18n::text(label),
                    egui::FontId::proportional(12.0),
                    p.ink,
                );
                if resp.clicked() {
                    match app {
                        Some(app) => st.phone_app = Some(*app),
                        None => {
                            st.phone_tab = *tab;
                            st.phone_list = true;
                            st.phone_contacts = *tab == PhoneTab::Contacts;
                            st.contacts = false;
                        }
                    }
                }
            }
        });
        ui.add_space(6.0);
    }
}

/// One app's screen inside the phone, with its hand-off button.
fn app_screen(ui: &mut egui::Ui, p: &Palette, world: &mut World, st: &mut ChatUi, actions: &mut Vec<ConvAction>, app: PhoneApp) {
    let (title, icon) = match app {
        PhoneApp::Map => (aurora_i18n::tr!("ui-chat-phone-map"), "map-pin"),
        PhoneApp::Marketplace => (aurora_i18n::tr!("ui-chat-phone-marketplace"), "shopping-cart"),
        PhoneApp::Browser => (aurora_i18n::tr!("ui-chat-phone-browser"), "globe"),
    };
    if ui.button(format!("< {}", aurora_i18n::tr!("ui-chat-phone-home"))).clicked() {
        st.phone_app = None;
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
    match app {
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
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Opens the viewer's Map window; your phone stays open.")
                    .size(12.5)
                    .color(p.muted),
            );
            ui.add_space(10.0);
            if ui.button(aurora_i18n::tr!("ui-chat-phone-map")).clicked() {
                actions.push(ConvAction::PhoneApp(PhoneApp::Map, None));
            }
        }
        PhoneApp::Marketplace => {
            ui.add(
                egui::TextEdit::singleline(&mut st.phone_market_text)
                    .hint_text(aurora_i18n::tr!("common-search"))
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Opens Second Life Marketplace in the viewer's Marketplace window, signed in; your phone stays open.")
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
                egui::RichText::new("Opens in the viewer's Browser window; your phone stays open.")
                    .size(12.5)
                    .color(p.muted),
            );
            ui.add_space(10.0);
            if ui.button(aurora_i18n::tr!("ui-chat-phone-browser")).clicked() {
                let q = st.phone_browser_text.trim().to_owned();
                actions.push(ConvAction::PhoneApp(PhoneApp::Browser, (!q.is_empty()).then_some(q)));
            }
        }
    }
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
                if entry(ui, p, pic, &name, &sub, 1, None) {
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
                if entry(ui, p, pic, &name, &sub, 0, None) {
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
    _actions: &mut Vec<ConvAction>,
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
    // pinned people across the top, iMessage-style
    let pinned: Vec<Uuid> = st
        .pinned
        .iter()
        .copied()
        .filter(|id| sessions.iter().any(|(other, _)| other == id))
        .take(4)
        .collect();
    if !pinned.is_empty() && st.phone_search.trim().is_empty() {
        ui.horizontal(|ui| {
            for id in &pinned {
                let name = sidebar::tab_title(world, id);
                if sidebar::kind(world, id) == sidebar::Kind::Private {
                    st.wanted_pics.insert(*id);
                }
                let (cell, resp) = ui.allocate_exact_size(egui::vec2(72.0, 84.0), egui::Sense::click());
                let pic = egui::Rect::from_center_size(egui::pos2(cell.center().x, cell.top() + 30.0), egui::Vec2::splat(56.0));
                super::super::widgets::avatar_disc(ui, p, pic, pics.get(id), &name, false);
                ui.painter().text(
                    egui::pos2(cell.center().x, cell.top() + 68.0),
                    egui::Align2::CENTER_CENTER,
                    name.split_whitespace().next().unwrap_or(&name),
                    egui::FontId::proportional(11.0),
                    p.muted,
                );
                if resp.clicked() {
                    st.phone_list = false;
                    st.select_tab(Some(*id));
                }
            }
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
                        if entry(ui, p, None, aurora_i18n::tr!("common-nearby-chat"), "", unread, Some("users")) {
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
                        if entry(ui, p, pic, &name, &preview, shown_unread, None) {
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
) -> bool {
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
    resp.clicked()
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
                Row::Nearby,
                Row::Conversation(id(3), 0),
                Row::Conversation(id(1), 0),
                Row::Conversation(id(2), 3),
            ]
        );
        assert_eq!(rows("", &[], &[], names), vec![Row::Nearby]);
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
