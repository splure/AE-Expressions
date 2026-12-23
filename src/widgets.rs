//! Controls from Splure OS Apex, drawn in this app's colours.

use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Mesh, Pos2, Rect, Response, Role, Sense, Shadow, Shape,
    Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::theme;

fn hover(ui: &Ui, response: &Response) -> f32 {
    ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.hovered() || response.has_focus(),
        0.1,
    )
}

/// Soft light around `rect`. Paint it before the thing that glows.
pub fn glow(rect: Rect, radius: u8, color: Color32, blur: u8) -> Shape {
    Shadow {
        offset: [0, 0],
        blur,
        spread: 0,
        color,
    }
    .as_shape(rect, radius)
    .into()
}

/// Round light that fades to nothing at `radius`.
pub fn light(center: Pos2, radius: Vec2, color: Color32) -> Shape {
    const RINGS: u32 = 12;
    const STEPS: u32 = 48;
    let mut mesh = Mesh::default();
    for ring in 0..=RINGS {
        let r = ring as f32 / RINGS as f32;
        let fade = (1.0 - r * r).powi(2);
        for step in 0..STEPS {
            let angle = std::f32::consts::TAU * step as f32 / STEPS as f32;
            mesh.colored_vertex(
                center + Vec2::angled(angle) * radius * r,
                color.gamma_multiply(fade),
            );
        }
    }
    for ring in 0..RINGS {
        for step in 0..STEPS {
            let next = (step + 1) % STEPS;
            let (inner, outer) = (ring * STEPS, (ring + 1) * STEPS);
            mesh.add_triangle(inner + step, outer + step, outer + next);
            mesh.add_triangle(inner + step, outer + next, inner + next);
        }
    }
    mesh.into()
}

pub fn emoji(ui: &Ui, center: Pos2, emoji: &str, size: f32) {
    ui.painter().text(
        // Emoji sit high in their line box.
        center + vec2(0.0, size * 0.13),
        Align2::CENTER_CENTER,
        emoji,
        theme::emoji(size),
        theme::TEXT,
    );
}

/// The app icon, with the same shape as `assets/icon.svg`.
pub fn logo(ui: &Ui, center: Pos2, size: f32) {
    let unit = size / 32.0;
    let p = ui.painter();
    p.rect_filled(
        Rect::from_center_size(center, Vec2::splat(size)),
        7.0 * unit,
        theme::LOGO_TILE,
    );
    for side in [-1.0, 1.0] {
        let points = [(3.0, -7.0), (10.0, 0.0), (3.0, 7.0)]
            .map(|(x, y)| center + vec2(x * side, y) * unit);
        p.line(points.to_vec(), Stroke::new(3.0 * unit, theme::LOGO_MARK));
        // Round the ends and the corner.
        for point in points {
            p.circle_filled(point, 1.5 * unit, theme::LOGO_MARK);
        }
    }
}

/// `count` is how many expressions the page holds; zero is not shown.
pub fn nav_item(
    ui: &mut Ui,
    icon: Option<&str>,
    label: &str,
    count: usize,
    color: Color32,
    selected: bool,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    ui.add_space(4.0);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, label));
    let t = hover(ui, &response);
    let text = if selected {
        ui.painter().add(glow(
            rect.shrink(2.0),
            theme::RADIUS,
            color.gamma_multiply(0.22),
            14,
        ));
        ui.painter()
            .rect_filled(rect, theme::RADIUS, color.gamma_multiply(0.16));
        color
    } else {
        ui.painter()
            .rect_filled(rect, theme::RADIUS, color.gamma_multiply(0.09 * t));
        theme::MUTED.lerp_to_gamma(theme::TEXT, t)
    };
    let mut x = rect.left() + 12.0;
    if let Some(icon) = icon {
        emoji(ui, pos2(x + 10.0, rect.center().y), icon, 18.0 + 2.0 * t);
        x += 32.0;
    }
    ui.painter().text(
        pos2(x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::nav(),
        text,
    );
    if count > 0 {
        ui.painter().text(
            pos2(rect.right() - 12.0, rect.center().y),
            Align2::RIGHT_CENTER,
            count.to_string(),
            theme::small(),
            if selected { color } else { theme::MUTED },
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Tinted button that glows on hover and turns solid when `done`.
pub fn button(
    ui: &Ui,
    rect: Rect,
    id: Id,
    icon: Option<&str>,
    label: &str,
    color: Color32,
    done: bool,
) -> bool {
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let t = hover(ui, &response);
    let lit = if done { 1.0 } else { t };
    let dim = if response.is_pointer_button_down_on() {
        0.75
    } else {
        1.0
    };
    let p = ui.painter();
    p.add(glow(
        rect,
        theme::FIELD_RADIUS,
        color.gamma_multiply(0.35 * lit),
        16,
    ));
    let (fill, text) = if done {
        (color, theme::BG)
    } else {
        // Opaque, so the glow stays outside the button.
        (
            theme::CARD.lerp_to_gamma(color, (0.18 + 0.14 * t) * dim),
            theme::TEXT,
        )
    };
    p.rect_filled(rect, theme::FIELD_RADIUS, fill);
    p.rect_stroke(
        rect,
        theme::FIELD_RADIUS,
        Stroke::new(1.0, color.gamma_multiply(0.45 + 0.55 * lit)),
        StrokeKind::Inside,
    );
    let galley = p.layout_no_wrap(label.to_owned(), theme::strong(), text);
    let size = galley.size();
    let space = if icon.is_some() { 24.0 } else { 0.0 };
    let left = rect.center().x - (size.x + space) / 2.0;
    if let Some(icon) = icon {
        emoji(ui, pos2(left + 8.0, rect.center().y), icon, 15.0);
    }
    p.galley(
        pos2(left + space, rect.center().y - size.y / 2.0),
        galley,
        text,
    );
    response.clicked()
}

/// Text link that underlines on hover and stays underlined when selected.
pub fn link(ui: &mut Ui, label: &str, on: bool) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::link(), Color32::PLACEHOLDER);
    let text = galley.size();
    let (rect, response) = ui.allocate_exact_size(vec2(text.x, 30.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Link, true, on, label));
    let t = hover(ui, &response);
    let s = ui
        .ctx()
        .animate_bool_with_time(response.id.with("on"), on, 0.18);
    let color = theme::MUTED
        .lerp_to_gamma(theme::TEXT, t)
        .lerp_to_gamma(theme::ACCENT, s);
    let at = rect.center() - text / 2.0;
    let p = ui.painter();
    p.hline(
        rect.x_range(),
        at.y + text.y + 1.0,
        Stroke::new(1.0, color.gamma_multiply(t.max(s))),
    );
    p.galley(at, galley, color);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Draws a pill with its left edge at `at`, centred on it vertically.
/// Returns its width.
pub fn badge(ui: &Ui, at: Pos2, label: &str, color: Color32) -> f32 {
    let p = ui.painter();
    let galley = p.layout_no_wrap(label.to_owned(), theme::badge(), color);
    let width = galley.size().x + 18.0;
    let rect = Rect::from_min_size(at - vec2(0.0, 10.0), vec2(width, 20.0));
    p.rect_filled(rect, 10.0, color.gamma_multiply(0.13));
    p.galley(rect.center() - galley.size() / 2.0, galley, color);
    width
}

pub fn toggle(ui: &mut Ui, icon: Option<&str>, label: &str, on: &mut bool) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    response.widget_info(|| WidgetInfo::selected(Role::Switch, true, *on, label));
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("on"), *on, 0.12);
    let h = hover(ui, &response);
    let mut x = rect.left() + 12.0;
    if let Some(icon) = icon {
        emoji(ui, pos2(x + 10.0, rect.center().y), icon, 16.0);
        x += 32.0;
    }
    let p = ui.painter();
    p.text(
        pos2(x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::body(),
        theme::MUTED.lerp_to_gamma(theme::TEXT, h),
    );
    let track =
        Rect::from_center_size(pos2(rect.right() - 32.0, rect.center().y), vec2(40.0, 20.0));
    p.rect_filled(track, 10.0, theme::ACCENT.gamma_multiply(t));
    p.rect_stroke(
        track,
        10.0,
        Stroke::new(1.0, theme::white(120.0 * (1.0 - t))),
        StrokeKind::Inside,
    );
    let x = track.left() + 10.0 + (track.width() - 20.0) * t;
    p.circle_filled(
        pos2(x, track.center().y),
        6.0 + h,
        theme::TEXT.lerp_to_gamma(theme::BG, t),
    );
    response.on_hover_cursor(CursorIcon::PointingHand);
}
