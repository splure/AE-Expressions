//! Custom titlebar, plus edge resizing for the undecorated window.

use eframe::egui::{
    Align2, Context, CursorIcon, Id, Pos2, Rect, ResizeDirection, Role, Sense, Stroke, StrokeKind,
    Ui, ViewportCommand, WidgetInfo, pos2, vec2,
};

use crate::{theme, widgets};

const BUTTON_WIDTH: f32 = 46.0;
const GRIP: f32 = 6.0;

#[derive(Clone, Copy)]
enum Action {
    Close,
    Maximize,
    Minimize,
}

/// Draws the bar and returns its area.
pub fn show(ui: &mut Ui, title: &str) -> Rect {
    let (bar, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::TITLEBAR_HEIGHT),
        Sense::hover(),
    );
    let maximized = is_maximized(ui.ctx());

    let drag = ui.interact(bar, Id::unique("titlebar"), Sense::click_and_drag());
    if drag.double_clicked() {
        ui.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if drag.drag_started() && resize_direction(ui.ctx()).is_none() {
        ui.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let x = bar.left() + 24.0;
    widgets::logo(ui, pos2(x + 10.0, bar.center().y), 20.0);
    ui.painter().text(
        pos2(x + 32.0, bar.center().y),
        Align2::LEFT_CENTER,
        title,
        theme::strong(),
        theme::TEXT,
    );

    let mut right = bar.right();
    for action in [Action::Close, Action::Maximize, Action::Minimize] {
        let rect = Rect::from_min_max(
            pos2(right - BUTTON_WIDTH, bar.top()),
            pos2(right, bar.bottom()),
        );
        right -= BUTTON_WIDTH;
        button(ui, rect, action, maximized);
    }
    bar
}

fn button(ui: &Ui, rect: Rect, action: Action, maximized: bool) {
    let (label, fill, command) = match action {
        Action::Close => ("Close", theme::CLOSE, ViewportCommand::Close),
        Action::Maximize => (
            if maximized { "Restore" } else { "Maximize" },
            theme::white(15.0),
            ViewportCommand::Maximized(!maximized),
        ),
        Action::Minimize => (
            "Minimize",
            theme::white(15.0),
            ViewportCommand::Minimized(true),
        ),
    };
    let response = ui.interact(rect, Id::unique(("titlebar", label)), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));

    let active = response.hovered() || response.has_focus();
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), active, 0.08);
    ui.painter().rect_filled(rect, 0.0, fill.gamma_multiply(t));
    let color = theme::MUTED.lerp_to_gamma(theme::TEXT, t);
    let stroke = Stroke::new(1.0, color);
    let c = rect.center();
    let r = 4.5;
    let line = |a: Pos2, b: Pos2| {
        ui.painter().line_segment([a, b], stroke);
    };
    match action {
        Action::Close => {
            line(c - vec2(r, r), c + vec2(r, r));
            line(c + vec2(r, -r), c + vec2(-r, r));
        }
        Action::Maximize if maximized => {
            let front = Rect::from_min_max(c + vec2(-r, -r + 2.0), c + vec2(r - 2.0, r));
            ui.painter()
                .rect_stroke(front, 0.0, stroke, StrokeKind::Middle);
            line(c + vec2(-r + 2.0, -r), c + vec2(r, -r));
            line(c + vec2(r, -r), c + vec2(r, r - 2.0));
        }
        Action::Maximize => {
            let square = Rect::from_center_size(c, vec2(r * 2.0, r * 2.0));
            ui.painter()
                .rect_stroke(square, 0.0, stroke, StrokeKind::Middle);
        }
        Action::Minimize => line(c - vec2(r, 0.0), c + vec2(r, 0.0)),
    }

    if response.clicked() {
        ui.send_viewport_cmd(command);
    }
}

/// Call last in the frame so the resize cursor wins over other widgets.
pub fn resize_edges(ctx: &Context) {
    let Some(direction) = resize_direction(ctx) else {
        return;
    };
    ctx.set_cursor_icon(match direction {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}

fn is_maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

fn resize_direction(ctx: &Context) -> Option<ResizeDirection> {
    if is_maximized(ctx) {
        return None;
    }
    let window = ctx.content_rect();
    let p = ctx.input(|i| i.pointer.hover_pos())?;
    let north = p.y < window.top() + GRIP;
    let south = p.y > window.bottom() - GRIP;
    let west = p.x < window.left() + GRIP;
    let east = p.x > window.right() - GRIP;
    Some(match (north, south, west, east) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (true, _, _, true) => ResizeDirection::NorthEast,
        (_, true, true, _) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::North,
        (_, true, ..) => ResizeDirection::South,
        (_, _, true, _) => ResizeDirection::West,
        (.., true) => ResizeDirection::East,
        _ => return None,
    })
}
