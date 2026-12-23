//! Titlebar search from Splure OS Apex.

use eframe::egui::{
    Align2, Area, CursorIcon, Frame, Id, Key, Margin, Order, Rect, Role, Sense, Stroke, StrokeKind,
    TextEdit, Ui, WidgetInfo, pos2, vec2,
};

use crate::{content::Library, theme, widgets};

const MAX: usize = 8;
const ROW: f32 = 48.0;
const PAD: f32 = 8.0;

#[derive(Default)]
pub struct Finder {
    text: String,
    selected: usize,
    open: bool,
    list: Option<Rect>,
}

impl Finder {
    /// Returns the entry the user picked, if any.
    pub fn show(&mut self, ui: &mut Ui, bar: Rect, lib: &Library, emoji: bool) -> Option<usize> {
        let width = (bar.width() - 2.0 * 180.0).min(420.0);
        let field = Rect::from_center_size(bar.center(), vec2(width, 34.0));
        let id = Id::unique("finder");
        if ui.input(|i| i.modifiers.command && i.key_pressed(Key::F)) {
            self.text.clear();
            ui.memory_mut(|m| m.request_focus(id));
        }

        let focused = ui.memory(|m| m.has_focus(id));
        let t = ui
            .ctx()
            .animate_bool_with_time(id.with("focus"), focused, 0.115);
        let border = theme::white(26.0).lerp_to_gamma(theme::ACCENT, t);
        ui.painter().add(widgets::glow(
            field,
            theme::FIELD_RADIUS,
            theme::ACCENT.gamma_multiply(0.25 * t),
            14,
        ));
        ui.painter()
            .rect_filled(field, theme::FIELD_RADIUS, theme::CARD);
        ui.painter().rect_stroke(
            field,
            theme::FIELD_RADIUS,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let mut left = 12.0;
        if emoji {
            let center = pos2(field.left() + 20.0, field.center().y);
            widgets::emoji(ui, center, "🔍", 14.0);
            left = 36.0;
        }
        let edit = Rect::from_min_max(
            field.min + vec2(left, 0.0),
            pos2(field.right() - 12.0, field.bottom()),
        );
        let response = ui.put(
            edit,
            TextEdit::singleline(&mut self.text)
                .id(id)
                .hint_text("Search expressions (Ctrl+F)")
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .font(theme::body())
                .text_color(theme::TEXT)
                .align(Align2::LEFT_CENTER)
                .desired_width(edit.width()),
        );
        if response.changed() {
            self.selected = 0;
            self.open = true;
        }
        if response.gained_focus() {
            self.open = true;
        }

        let mut hits = lib.search(&self.text);
        hits.truncate(MAX);
        let n = hits.len();
        if response.has_focus() && n > 0 {
            let (down, up) =
                ui.input(|i| (i.key_pressed(Key::ArrowDown), i.key_pressed(Key::ArrowUp)));
            if down {
                self.selected = (self.selected + 1) % n;
            }
            if up {
                self.selected = (self.selected + n - 1) % n;
            }
        }
        self.selected = self.selected.min(n.saturating_sub(1));

        let (enter, escape) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
        if escape && self.open {
            *self = Self::default();
            response.surrender_focus();
            return None;
        }
        if enter && response.lost_focus() && n > 0 {
            let pick = hits[self.selected];
            *self = Self::default();
            return Some(pick);
        }
        let pressed_outside = ui.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer.interact_pos().is_some_and(|p| {
                    !field.contains(p) && !self.list.is_some_and(|l| l.contains(p))
                })
        });
        if pressed_outside {
            self.open = false;
        }
        if !self.open || self.text.trim().is_empty() {
            self.list = None;
            return None;
        }

        let list = Rect::from_min_size(
            field.left_bottom() + vec2(0.0, 6.0),
            vec2(width, PAD * 2.0 + n.max(1) as f32 * ROW),
        );
        self.list = Some(list);
        let pick = self.results(ui, list, &hits, lib, emoji);
        if pick.is_some() {
            *self = Self::default();
        }
        pick
    }

    fn results(
        &mut self,
        ui: &Ui,
        list: Rect,
        hits: &[usize],
        lib: &Library,
        emoji: bool,
    ) -> Option<usize> {
        let mut pick = None;
        Area::new(Id::unique("finder-list"))
            .order(Order::Foreground)
            .fixed_pos(list.min)
            .show(ui.ctx(), |ui| {
                ui.set_min_size(list.size());
                let p = ui.painter().clone();
                p.rect_filled(list, theme::FIELD_RADIUS, theme::POPUP);
                p.rect_stroke(
                    list,
                    theme::FIELD_RADIUS,
                    Stroke::new(1.0, theme::white(20.0)),
                    StrokeKind::Inside,
                );
                if hits.is_empty() {
                    p.text(
                        pos2(list.left() + 20.0, list.center().y),
                        Align2::LEFT_CENTER,
                        "No matches. Try \"wiggle\" or \"scale\".",
                        theme::body(),
                        theme::MUTED,
                    );
                    return;
                }
                for (k, &hit) in hits.iter().enumerate() {
                    let entry = &lib.entries[hit];
                    let look = theme::section(entry.section);
                    let row = Rect::from_min_size(
                        list.min + vec2(6.0, PAD + k as f32 * ROW),
                        vec2(list.width() - 12.0, ROW),
                    );
                    let response = ui
                        .interact(row, Id::unique(("finder-row", k)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &entry.title));
                    // Follow the mouse only when it moves, so arrow keys still work.
                    if response.hovered() && ui.input(|i| i.pointer.is_moving()) {
                        self.selected = k;
                    }
                    if k == self.selected {
                        p.rect_filled(row, theme::RADIUS, look.color.gamma_multiply(0.16));
                    }
                    let mut x = 14.0;
                    if emoji {
                        widgets::emoji(
                            ui,
                            pos2(row.left() + 24.0, row.center().y),
                            look.emoji,
                            20.0,
                        );
                        x = 46.0;
                    }
                    p.text(
                        row.min + vec2(x, 7.0),
                        Align2::LEFT_TOP,
                        &entry.title,
                        theme::body(),
                        theme::TEXT,
                    );
                    let mut detail = lib.sections[entry.section].title.clone();
                    if !entry.tags.is_empty() {
                        detail += "  ·  ";
                        detail += &entry.tags.join(", ");
                    }
                    p.text(
                        row.min + vec2(x, 26.0),
                        Align2::LEFT_TOP,
                        detail,
                        theme::small(),
                        theme::MUTED,
                    );
                    if response.clicked() {
                        pick = Some(hit);
                    }
                }
            });
        pick
    }
}
