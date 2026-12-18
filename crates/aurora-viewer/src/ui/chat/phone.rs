//! DREAMZ phone conversations: the Conversations window as an iPhone.
//! The phone shows a Messages list first -- only current messages:
//! nearby chat and every open conversation (pinned first) with its
//! last message and unread count. People are separate: contacts and
//! friends live in the People window (the header's People button
//! opens its friends tab), never as rows of Messages. Tapping a
//! conversation opens its iMessage thread inside the same phone,
//! with a back chevron to the list. The thread itself is the classic
//! pane (`super::classic_pane`): the same bubbles, receipts, typing
//! bubble, call strip and field.

use super::{ChatUi, ConvAction, presence, sidebar};
use crate::theme::Palette;
use crate::world::World;
use std::collections::HashMap;
use uuid::Uuid;

/// The phone's width: an iPhone's, never wider than the window.
const PHONE_W: f32 = 392.0;
/// Height of one Messages row.
const ROW_H: f32 = 64.0;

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

/// Draw the phone in the Conversations window's body (`h` tall).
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
) {
    let avail = ui.available_rect_before_wrap();
    let width = PHONE_W.min(avail.width());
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
    for i in 0..4 {
        let x = screen.right() - 52.0 + i as f32 * 7.0;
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
        egui::Rect::from_min_size(egui::pos2(screen.right() - 22.0, screen.top() + 11.0), egui::vec2(18.0, 10.0)),
        3.0,
        egui::Stroke::new(1.0, p.muted),
        egui::StrokeKind::Inside,
    );
    ui.painter().rect_filled(
        egui::Rect::from_min_size(egui::pos2(screen.right() - 20.0, screen.top() + 13.0), egui::vec2(12.0, 6.0)),
        2.0,
        p.success,
    );
    // home indicator
    ui.painter().rect_filled(
        egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.bottom() - 7.0), egui::vec2(120.0, 4.0)),
        2.0,
        p.muted,
    );

    let body = egui::Rect::from_min_max(
        egui::pos2(screen.left() + 8.0, screen.top() + 34.0),
        egui::pos2(screen.right() - 8.0, screen.bottom() - 16.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
        ui.set_clip_rect(body);
        if st.phone_list {
            list(ui, p, pics, world, st, actions);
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
            // People are separate from Messages: contacts and friends
            // live in the People window, one tap away, never as rows
            // of this list.
            let people = ui.interact(
                egui::Rect::from_min_size(ui.cursor().min, egui::vec2(92.0, 30.0)),
                egui::Id::unique("phone_people"),
                egui::Sense::click(),
            );
            if people.hovered() {
                ui.painter().rect_filled(people.rect, egui::CornerRadius::same(14), p.field); // theme-guard: content — iPhone row shape
            }
            super::thread::paint_icon(
                ui.painter(),
                "users",
                egui::Rect::from_min_size(people.rect.min + egui::vec2(8.0, 5.0), egui::Vec2::splat(20.0)),
                p.violet_light,
            );
            ui.painter().text(
                people.rect.min + egui::vec2(34.0, 15.0),
                egui::Align2::LEFT_CENTER,
                aurora_i18n::tr!("common-people"),
                egui::FontId::proportional(14.0),
                p.violet_light,
            );
            if people.clicked() {
                actions.push(ConvAction::OpenPeople(1));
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
            egui::RichText::new(aurora_i18n::tr!("ui-chat-phone-no-current-messages"))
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
    let painter = ui.painter().with_clip_rect(rect);
    painter.text(
        egui::pos2(disc.right() + 12.0, rect.center().y - 11.0),
        egui::Align2::LEFT_CENTER,
        name,
        egui::FontId::proportional(15.0),
        p.ink,
    );
    if !preview.is_empty() {
        painter.text(
            egui::pos2(disc.right() + 12.0, rect.center().y + 12.0),
            egui::Align2::LEFT_CENTER,
            preview,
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
    fn search_filters_current_conversations_only() {
        let sessions = vec![(id(1), 0)];
        let names = |_: &Uuid| "Ann".to_owned();
        // a friend's name finds nothing here: no open conversation
        assert_eq!(rows("dee", &[], &sessions, names), Vec::<Row>::new());
        assert_eq!(rows("ann", &[], &sessions, names), vec![Row::Conversation(id(1), 0)]);
    }
}
