#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anim;
mod content;
mod finder;
mod snow;
mod theme;
mod titlebar;
mod widgets;
mod win;

use std::time::Duration;

use content::{Entry, Library, Style};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Id, Label, Margin, Panel, Rect, ScrollArea, Sense,
    Shape, Stroke, StrokeKind, TextFormat, Ui, emath::TSTransform, pos2, text::LayoutJob, vec2,
};

const TITLE: &str = "AE Expressions";
const COPIED_SECS: f64 = 1.2;
const FLASH_SECS: f64 = 1.2;
/// Entrance motion runs at this multiple of its normal speed on page switches.
const SWITCH_SPEED: f32 = 2.0;

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("assets/icon.png is a valid PNG");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_icon(icon)
            .with_inner_size([1040.0, 720.0])
            .with_min_inner_size([740.0, 600.0])
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(TITLE, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

struct App {
    lib: Library,
    tags: Vec<String>,
    /// `None` is the All page.
    page: Option<usize>,
    tag: Option<usize>,
    finder: finder::Finder,
    /// Whether a colour emoji font was found.
    emoji: bool,
    /// Last copied entry and when.
    copied: Option<(usize, f64)>,
    /// Entry to scroll to on the next frame.
    target: Option<usize>,
    /// Entry outlined after a search, and when.
    flash: Option<(usize, f64)>,
    opened_at: f64,
    speed: f32,
    /// Scroll distance left on the current page, from the last frame.
    remaining: f32,
    reduced_motion: bool,
    december: bool,
    snow_on: bool,
    snow: snow::Snow,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let emoji = theme::apply(&cc.egui_ctx);
        win::round_corners(cc);
        let lib = content::parse(include_str!("../assets/expressions.md"));
        let snow_off = cc
            .storage
            .and_then(|s| s.get_string("snow"))
            .is_some_and(|s| s == "off");
        Self {
            tags: lib.common_tags(),
            lib,
            page: None,
            tag: None,
            finder: finder::Finder::default(),
            emoji,
            copied: None,
            target: None,
            flash: None,
            opened_at: 0.0,
            speed: 1.0,
            remaining: f32::MAX,
            reduced_motion: !win::animations_enabled(),
            december: win::is_december(),
            snow_on: !snow_off,
            snow: snow::Snow::new(),
        }
    }

    fn go(&mut self, page: Option<usize>, now: f64) {
        if page != self.page {
            self.page = page;
            self.opened_at = now;
            self.speed = SWITCH_SPEED;
            self.remaining = f32::MAX;
        }
    }

    fn icon(&self, emoji: &'static str) -> Option<&'static str> {
        self.emoji.then_some(emoji)
    }

    fn look(&self) -> theme::Look {
        self.page.map_or(theme::ALL, theme::section)
    }

    fn visible(&self) -> Vec<usize> {
        let tag = self.tag.map(|t| &self.tags[t]);
        (0..self.lib.entries.len())
            .filter(|&i| {
                let entry = &self.lib.entries[i];
                match self.page {
                    Some(section) => entry.section == section,
                    None => entry.code.is_some() && tag.is_none_or(|t| entry.tags.contains(t)),
                }
            })
            .collect()
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::BG.to_normalized_gamma_f32()
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let snow = if self.snow_on { "on" } else { "off" };
        storage.set_string("snow", snow.to_owned());
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let now = ui.input(|i| i.time);
        let window = ui.max_rect();
        // Light behind the page title, in the section's colour. The panels have no
        // fill, so it carries across them.
        ui.painter().rect_filled(window, 0.0, theme::BG);
        ui.painter().add(widgets::light(
            window.left_top() + vec2(theme::NAV_WIDTH + 130.0, 60.0),
            vec2(520.0, 230.0),
            self.look().color.gamma_multiply(0.2),
        ));
        let plain = Frame::new();
        Panel::top("titlebar")
            .frame(plain)
            .show_separator_line(false)
            .resizable(false)
            .show(ui, |ui| {
                let bar = titlebar::show(ui, TITLE);
                if let Some(entry) = self.finder.show(ui, bar, &self.lib, self.emoji) {
                    self.go(Some(self.lib.entries[entry].section), now);
                    self.target = Some(entry);
                    self.flash = Some((entry, now));
                }
            });
        Panel::left("nav")
            .frame(plain.inner_margin(Margin {
                left: 12,
                right: 10,
                top: 12,
                bottom: 12,
            }))
            .show_separator_line(false)
            .resizable(false)
            .exact_size(theme::NAV_WIDTH)
            .show(ui, |ui| self.nav(ui, now));
        egui::CentralPanel::default()
            .frame(plain)
            .show(ui, |ui| self.page(ui, now));
        self.paint_snow(ui, window);
        titlebar::resize_edges(ui.ctx());
    }
}

impl App {
    fn nav(&mut self, ui: &mut Ui, now: f64) {
        let mut go = None;
        let pages = std::iter::once((None, "All")).chain(
            self.lib
                .sections
                .iter()
                .enumerate()
                .map(|(i, s)| (Some(i), s.title.as_str())),
        );
        for (page, label) in pages {
            let look = page.map_or(theme::ALL, theme::section);
            let count = self
                .lib
                .entries
                .iter()
                .filter(|e| e.code.is_some() && page.is_none_or(|p| e.section == p))
                .count();
            let icon = self.icon(look.emoji);
            if widgets::nav_item(ui, icon, label, count, look.color, page == self.page) {
                go = Some(page);
            }
        }
        if let Some(page) = go {
            self.go(page, now);
        }
        if self.december && ui.available_height() >= 32.0 {
            ui.add_space(ui.available_height() - 32.0);
            let icon = self.icon("❄️");
            widgets::toggle(ui, icon, "Snow", &mut self.snow_on);
        }
    }

    fn page(&mut self, ui: &mut Ui, now: f64) {
        let fx = if self.reduced_motion {
            f32::MAX
        } else {
            (now - self.opened_at) as f32 * self.speed
        };
        if fx < 2.5 {
            ui.request_repaint();
        }
        let entries = self.visible();
        let view = ui.max_rect();
        let output = ScrollArea::vertical()
            .id_salt((self.page, self.tag))
            .auto_shrink(false)
            .show(ui, |ui| {
                Frame::new()
                    .inner_margin(Margin {
                        left: 24,
                        right: 24,
                        top: 12,
                        bottom: 32,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width().min(theme::CONTENT_WIDTH));
                        self.header(ui, fx);
                        for i in entries {
                            self.card(ui, i, now, fx, view);
                            ui.add_space(12.0);
                        }
                    });
            });
        self.remaining =
            output.content_size.y - output.inner_rect.height() - output.state.clamped_offset().y;
    }

    fn header(&mut self, ui: &mut Ui, fx: f32) {
        let (title, summary) = match self.page {
            Some(i) => {
                let section = &self.lib.sections[i];
                (section.title.as_str(), section.summary.as_str())
            }
            None => (
                "All expressions",
                "Pick a property, copy an expression, then `Alt`-click that property's stopwatch in After Effects and paste.",
            ),
        };
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
        let mut at = rect.min;
        if let Some(icon) = self.icon(self.look().emoji) {
            rise(ui, anim::fade_up(fx, 0.0), |ui| {
                widgets::emoji(ui, rect.left_center() + vec2(18.0, -2.0), icon, 32.0);
            });
            at.x += 50.0;
        }
        let galley = ui
            .painter()
            .layout_no_wrap(title.to_owned(), theme::title(), theme::TEXT);
        let shown = galley.size().x * anim::wipe(fx).max(0.0);
        let clip = Rect::from_min_size(at, vec2(shown, rect.height()));
        ui.painter()
            .with_clip_rect(clip.intersect(ui.clip_rect()))
            .galley(at, galley, theme::TEXT);

        rise(ui, anim::fade_up(fx, 0.3), |ui| {
            ui.label(rich_text(summary));
        });
        ui.add_space(12.0);
        if self.page.is_none() {
            rise(ui, anim::fade_up(fx, 0.45), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(20.0, 0.0);
                    if widgets::link(ui, "All", self.tag.is_none()) {
                        self.tag = None;
                    }
                    for (i, tag) in self.tags.iter().enumerate() {
                        if widgets::link(ui, tag, self.tag == Some(i)) {
                            self.tag = Some(i);
                        }
                    }
                });
            });
            ui.add_space(16.0);
        }
    }

    fn card(&mut self, ui: &mut Ui, index: usize, now: f64, fx: f32, view: Rect) {
        let top = ui.cursor().top() - view.top();
        let mut motion = anim::fade_up(fx, 0.6);
        if !self.reduced_motion {
            motion = motion.then(anim::scroll_in(top, view.height(), self.remaining));
        }
        let entry = &self.lib.entries[index];
        let color = theme::section(entry.section).color;
        // The section page already shows its emoji in the title.
        let mark = self
            .icon(theme::section(entry.section).emoji)
            .filter(|_| self.page.is_none());
        let emoji = self.emoji;
        let copied = &mut self.copied;
        let rect = rise(ui, motion, |ui| {
            let under = ui.painter().add(Shape::Noop);
            let rect = Frame::new()
                .fill(theme::CARD)
                .corner_radius(theme::RADIUS)
                .inner_margin(18)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    show_entry(ui, entry, index, now, copied, color, mark, emoji);
                })
                .response
                .rect;
            let hovered = ui.rect_contains_pointer(rect);
            let mut glow = 0.5
                * ui.ctx()
                    .animate_bool_with_time(Id::unique(("card", index)), hovered, 0.1);
            if let Some((_, at)) = self.flash.filter(|(i, _)| *i == index) {
                let left = 1.0 - (now - at) / FLASH_SECS;
                if left > 0.0 {
                    glow = glow.max(left as f32);
                    ui.request_repaint();
                }
            }
            ui.painter().set(
                under,
                widgets::glow(rect, theme::RADIUS, color.gamma_multiply(0.36 * glow), 22),
            );
            ui.painter().rect_stroke(
                rect,
                theme::RADIUS,
                Stroke::new(1.0, color.gamma_multiply(0.16 + 0.84 * glow)),
                StrokeKind::Inside,
            );
            rect
        });
        if self.target == Some(index) {
            self.target = None;
            ui.scroll_to_rect(rect.expand(16.0), Some(Align::Min));
        }
    }

    fn paint_snow(&mut self, ui: &Ui, window: Rect) {
        let on = self.december && self.snow_on && !self.reduced_motion;
        let amount = ui.ctx().animate_bool_with_time(Id::unique("snow"), on, 0.4);
        // Paused in the background so it never competes with After Effects.
        let (dt, focused) = ui.input(|i| (i.stable_dt.min(0.1), i.focused));
        let dt = if focused { dt } else { 0.0 };
        self.snow.paint(ui.painter(), window, dt, amount);
        if amount > 0.0 && focused {
            ui.request_repaint();
        }
    }
}

/// Paints `add` shifted and faded, without changing the layout.
fn rise<R>(ui: &mut Ui, motion: anim::Rise, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.multiply_opacity(motion.alpha);
        ui.with_visual_transform(TSTransform::from_translation(vec2(0.0, motion.dy)), add)
            .inner
    })
    .inner
}

#[expect(clippy::too_many_arguments)]
fn show_entry(
    ui: &mut Ui,
    entry: &Entry,
    index: usize,
    now: f64,
    copied: &mut Option<(usize, f64)>,
    color: Color32,
    mark: Option<&str>,
    emoji: bool,
) {
    let height = if entry.code.is_some() { 34.0 } else { 26.0 };
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let mut x = row.left();
    if let Some(mark) = mark {
        widgets::emoji(ui, pos2(x + 10.0, row.center().y), mark, 18.0);
        x += 30.0;
    }
    ui.painter().text(
        pos2(x, row.center().y),
        Align2::LEFT_CENTER,
        &entry.title,
        theme::heading(),
        theme::TEXT,
    );

    if let Some(code) = &entry.code {
        let just_copied = copied.is_some_and(|(i, at)| i == index && now - at < COPIED_SECS);
        let rect = Rect::from_min_max(pos2(row.right() - 104.0, row.top()), row.max);
        let (icon, label) = if just_copied {
            ("✅", "Copied!")
        } else {
            ("📋", "Copy")
        };
        let icon = emoji.then_some(icon);
        let id = Id::unique(("copy", index));
        if widgets::button(ui, rect, id, icon, label, color, just_copied) {
            ui.copy_text(code.clone());
            *copied = Some((index, now));
            ui.request_repaint_after(Duration::from_secs_f64(COPIED_SECS));
        }
    }

    if !entry.tags.is_empty() {
        ui.add_space(4.0);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        let label = ui.painter().text(
            row.left_center(),
            Align2::LEFT_CENTER,
            "Paste on",
            theme::small(),
            theme::MUTED,
        );
        let mut x = label.right() + 8.0;
        for tag in &entry.tags {
            x += widgets::badge(ui, pos2(x, row.center().y), tag, color) + 6.0;
        }
    }

    for text in &entry.text {
        ui.add_space(6.0);
        ui.label(rich_text(text));
    }

    if let Some(code) = &entry.code {
        ui.add_space(12.0);
        Frame::new()
            .fill(theme::BG)
            .corner_radius(theme::FIELD_RADIUS)
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(Label::new(highlight(code, color)).wrap());
            });
    }
}

fn format(font: FontId, color: Color32, line_height: f32) -> TextFormat {
    TextFormat {
        line_height: Some(line_height),
        ..TextFormat::simple(font, color)
    }
}

fn rich_text(text: &str) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (style, span) in content::inline(text) {
        let (font, color) = match style {
            Style::Plain => (theme::body(), theme::MUTED),
            Style::Bold => (theme::strong(), theme::TEXT),
            Style::Code => (theme::code(), theme::TEXT),
        };
        job.append(span, 0.0, format(font, color, 21.0));
    }
    job
}

/// Dims comments and colours numbers and strings, the parts you tweak.
fn highlight(code: &str, accent: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut add = |part: &str, color| {
        if !part.is_empty() {
            job.append(part, 0.0, format(theme::code(), color, 20.0));
        }
    };
    for line in code.split_inclusive('\n') {
        let (source, comment) = line.split_at(line.find("//").unwrap_or(line.len()));
        for (literal, part) in content::literals(source) {
            add(part, if literal { accent } else { theme::TEXT });
        }
        add(comment, theme::MUTED);
    }
    job
}
