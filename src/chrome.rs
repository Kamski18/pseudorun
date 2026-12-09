//! Chrome shared by the toolbar, inspector and console: drawn icons and the
//! two control shapes the app uses (ghost button, accent button).

use crate::theme::{self, Theme, RADIUS_CHIP, RADIUS_CONTROL};
use egui::{
    Align, Align2, Color32, FontId, Layout, Pos2, Rect, Response, Rounding, Sense, Shape, Stroke, Ui,
    Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    New,
    Open,
    Save,
    Export,
    Play,
    Pause,
    Stop,
    Trash,
    ChevronDown,
    ChevronUp,
    Terminal,
    Problem,
    Check,
    Minus,
    Plus,
}

/// Draws `icon` inside `rect` on a 16-unit grid, one stroke weight throughout.
pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width() / 16.0;
    let at = |x: f32, y: f32| Pos2::new(rect.min.x + x * s, rect.min.y + y * s);
    let stroke = Stroke::new(1.5 * s, color);
    let line = |points: Vec<Pos2>| {
        painter.add(Shape::line(points, stroke));
    };
    let closed = |points: Vec<Pos2>| {
        painter.add(Shape::closed_line(points, stroke));
    };
    let fill = |points: Vec<Pos2>| {
        painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
    };

    match icon {
        Icon::New => {
            closed(vec![
                at(4.0, 2.5),
                at(9.5, 2.5),
                at(12.5, 5.5),
                at(12.5, 13.5),
                at(3.5, 13.5),
                at(3.5, 2.5),
            ]);
            line(vec![at(9.5, 2.5), at(9.5, 5.5), at(12.5, 5.5)]);
        }
        Icon::Open => closed(vec![
            at(2.5, 12.5),
            at(2.5, 4.0),
            at(6.5, 4.0),
            at(8.0, 6.0),
            at(13.5, 6.0),
            at(13.5, 12.5),
        ]),
        Icon::Save => {
            painter.rect_stroke(
                Rect::from_min_max(at(3.0, 2.5), at(13.0, 13.5)),
                Rounding::same(1.5 * s),
                stroke,
            );
            painter.rect_stroke(
                Rect::from_min_max(at(5.5, 2.5), at(10.5, 6.5)),
                Rounding::same(0.8 * s),
                stroke,
            );
            painter.rect_stroke(
                Rect::from_min_max(at(5.0, 9.5), at(11.0, 13.5)),
                Rounding::same(0.8 * s),
                stroke,
            );
        }
        Icon::Export => {
            line(vec![at(3.0, 10.0), at(3.0, 13.5), at(13.0, 13.5), at(13.0, 10.0)]);
            line(vec![at(8.0, 3.0), at(8.0, 10.0)]);
            line(vec![at(5.0, 6.0), at(8.0, 3.0), at(11.0, 6.0)]);
        }
        Icon::Play => fill(vec![at(5.5, 3.5), at(12.0, 8.0), at(5.5, 12.5)]),
        Icon::Pause => {
            painter.rect_filled(Rect::from_min_max(at(5.0, 4.0), at(7.2, 12.0)), 0.8 * s, color);
            painter.rect_filled(Rect::from_min_max(at(8.8, 4.0), at(11.0, 12.0)), 0.8 * s, color);
        }
        Icon::Stop => {
            painter.rect_filled(
                Rect::from_min_max(at(3.8, 3.8), at(12.2, 12.2)),
                Rounding::same(2.0 * s),
                color,
            );
        }
        Icon::Minus => line(vec![at(3.5, 8.0), at(12.5, 8.0)]),
        Icon::Plus => {
            line(vec![at(3.5, 8.0), at(12.5, 8.0)]);
            line(vec![at(8.0, 3.5), at(8.0, 12.5)]);
        }
        Icon::Trash => {
            line(vec![at(3.0, 5.0), at(13.0, 5.0)]);
            line(vec![at(6.0, 5.0), at(6.0, 3.0), at(10.0, 3.0), at(10.0, 5.0)]);
            line(vec![at(4.6, 5.0), at(5.6, 13.2), at(10.4, 13.2), at(11.4, 5.0)]);
        }
        Icon::ChevronDown => line(vec![at(4.5, 6.5), at(8.0, 10.0), at(11.5, 6.5)]),
        Icon::ChevronUp => line(vec![at(4.5, 9.5), at(8.0, 6.0), at(11.5, 9.5)]),
        Icon::Terminal => {
            painter.rect_stroke(
                Rect::from_min_max(at(2.0, 3.5), at(14.0, 12.5)),
                Rounding::same(1.6 * s),
                stroke,
            );
            line(vec![at(4.8, 6.6), at(6.9, 8.4), at(4.8, 10.2)]);
            line(vec![at(8.4, 10.2), at(11.0, 10.2)]);
        }
        Icon::Problem => {
            painter.circle_stroke(at(8.0, 8.0), 5.6 * s, stroke);
            line(vec![at(8.0, 5.2), at(8.0, 8.6)]);
            painter.circle_filled(at(8.0, 10.9), 0.85 * s, color);
        }
        Icon::Check => line(vec![at(3.6, 8.4), at(6.6, 11.4), at(12.4, 5.2)]),
    }
}

/// One row of a list: content on the left, something aligned right, both
/// centered in a fixed height so rows keep a predictable rhythm.
pub fn row(
    ui: &mut Ui,
    height: f32,
    left: impl FnOnce(&mut Ui),
    right: impl FnOnce(&mut Ui),
) {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), height),
        Layout::left_to_right(Align::Center),
        |ui| {
            left(ui);
            // Keep a lane free for the floating scroll bar at the panel edge.
            let width = (ui.available_width() - 16.0).max(40.0);
            ui.allocate_ui_with_layout(
                Vec2::new(width, height),
                Layout::right_to_left(Align::Center),
                |ui| right(ui),
            );
        },
    );
}

/// Hover lights up over 90 ms; a press lands on the very next frame.
fn lit(ui: &Ui, response: &Response, on: bool) -> f32 {
    if response.is_pointer_button_down_on() {
        return 1.0;
    }
    ui.ctx().animate_bool_with_time_and_easing(
        response.id,
        on,
        0.09,
        egui::emath::easing::quadratic_out,
    )
}

/// The chip under a pointer: hover is the theme's wash, press is a touch deeper.
fn wash(theme: &Theme, t: f32, pressed: bool) -> Color32 {
    if pressed {
        theme::mix(theme.hover, theme.text, 0.10)
    } else {
        theme::alpha(theme.hover, (t * 255.0) as u8)
    }
}

/// A 28 px square button that shows only its icon until hovered.
pub fn icon_button(
    ui: &mut Ui,
    theme: &Theme,
    icon: Icon,
    tip: &str,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), sense);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let t = if enabled { lit(ui, &response, hovered) } else { 0.0 };
    if t > 0.0 {
        ui.painter().rect_filled(
            rect,
            Rounding::same(RADIUS_CHIP + 1.0),
            wash(theme, t, pressed),
        );
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let color = if enabled {
        theme::mix(theme.muted, theme.text, t)
    } else {
        theme::alpha(theme.faint, 200)
    };
    paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
        icon,
        color,
    );
    if enabled {
        response.on_hover_text(tip)
    } else {
        response
    }
}

/// A quiet button: text only, fill on hover, dimmed when unavailable.
pub fn ghost_button(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    size: Vec2,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let t = if enabled {
        lit(ui, &response, hovered || response.has_focus())
    } else {
        0.0
    };
    if t > 0.0 {
        ui.painter().rect_filled(
            rect,
            Rounding::same(RADIUS_CONTROL),
            wash(theme, t, pressed),
        );
        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    let color = if enabled {
        theme::mix(theme.muted, theme.text, t)
    } else {
        theme.faint
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::sans(12.0),
        color,
    );
    response
}

/// The one accented control: filled with the accent, icon and semibold label.
pub fn accent_action(
    ui: &mut Ui,
    theme: &Theme,
    icon: Icon,
    label: &str,
    size: Vec2,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let pressed = enabled && response.is_pointer_button_down_on();
    let t = if enabled {
        lit(ui, &response, response.hovered())
    } else {
        0.0
    };
    let (fill, ink) = if !enabled {
        (theme.hover, theme.faint)
    } else if pressed {
        (
            theme::mix(theme.accent, egui::Color32::BLACK, 0.18),
            theme.accent_text,
        )
    } else {
        (theme::mix(theme.accent, hover_of(theme.accent), t), theme.accent_text)
    };
    // The face contracts under the pointer while the label stays put.
    let face = if pressed { rect.shrink(0.5) } else { rect };
    let painter = ui.painter();
    painter.rect_filled(face, Rounding::same(RADIUS_CONTROL), fill);
    if !enabled {
        painter.rect_stroke(
            rect,
            Rounding::same(RADIUS_CONTROL),
            Stroke::new(1.0_f32, theme.hairline),
        );
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let galley = painter.layout_no_wrap(label.to_owned(), theme::semibold(12.0), ink);
    let gap = 6.0;
    let group = 14.0 + gap + galley.size().x;
    let left = rect.center().x - group * 0.5;
    let icon_rect = egui::Rect::from_min_size(
        egui::Pos2::new(left, rect.center().y - 7.0),
        Vec2::splat(14.0),
    );
    paint(painter, icon_rect, icon, ink);
    painter.galley(
        egui::Pos2::new(left + 14.0 + gap, rect.center().y - galley.size().y * 0.5),
        galley,
        ink,
    );
    response
}

fn hover_of(color: Color32) -> Color32 {
    // Nudge toward the light in dark mode and toward depth in light mode.
    let lift = |v: u8| {
        if color.r() as u32 + color.g() as u32 + color.b() as u32 > 380 {
            v.saturating_sub(16)
        } else {
            v.saturating_add(14)
        }
    };
    Color32::from_rgb(lift(color.r()), lift(color.g()), lift(color.b()))
}

pub fn vrule(ui: &mut Ui, theme: &Theme, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, height), Sense::hover());
    ui.painter()
        .vline(rect.center().x, rect.y_range(), Stroke::new(1.0_f32, theme.hairline));
}

/// Equal-width segments in a sunken track; the selected one reads as raised paper.
pub fn segmented(
    ui: &mut Ui,
    theme: &Theme,
    width: f32,
    height: f32,
    labels: &[&str],
    selected: usize,
) -> Option<usize> {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        Rounding::same(RADIUS_CONTROL + 1.0),
        theme.raised,
        Stroke::new(1.0_f32, theme.hairline),
    );
    let inset = 3.0;
    let gap = 2.0;
    let segments = labels.len().max(1) as f32;
    let each = (rect.width() - inset * 2.0 - gap * (segments - 1.0)) / segments;
    let slot_at = |index: f32| {
        Rect::from_min_size(
            Pos2::new(
                rect.left() + inset + (each + gap) * index,
                rect.top() + inset,
            ),
            Vec2::new(each, rect.height() - inset * 2.0),
        )
    };

    // The selection travels between slots instead of teleporting.
    let slide_id = ui.id().with(("segment_slide", labels.first().copied()));
    let mut shown: f32 = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(slide_id, selected as f32));
    let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.001, 0.05);
    shown += (selected as f32 - shown) * (1.0 - (-dt / 0.05).exp());
    if (selected as f32 - shown).abs() < 0.002 {
        shown = selected as f32;
    } else {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(slide_id, shown));
    painter.rect(
        slot_at(shown),
        Rounding::same(RADIUS_CHIP + 1.0),
        theme.thumb,
        Stroke::new(1.0_f32, theme.hairline),
    );

    let mut clicked = None;
    for (index, label) in labels.iter().enumerate() {
        let slot = slot_at(index as f32);
        let response = ui.interact(slot, ui.id().with(("segment", index)), Sense::click());
        let active = index == selected;
        let hovered = response.hovered();
        let pressed = response.is_pointer_button_down_on();
        let t = lit(ui, &response, hovered);
        if !active && t > 0.0 {
            painter.rect_filled(
                slot,
                Rounding::same(RADIUS_CHIP + 1.0),
                wash(theme, t, pressed),
            );
        }
        if hovered && !active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        // The label warms as the pill arrives under it.
        let lit = ui.ctx().animate_bool_with_time_and_easing(
            response.id.with("label"),
            active,
            0.16,
            egui::emath::easing::quadratic_out,
        );
        painter.text(
            slot.center(),
            Align2::CENTER_CENTER,
            label,
            if active {
                theme::semibold(11.5)
            } else {
                theme::sans(11.5)
            },
            theme::mix(theme.muted, theme.text, lit),
        );
        if response.clicked() {
            clicked = Some(index);
        }
    }
    clicked
}

/// A small bordered button for secondary actions inside panels.
pub fn soft_button(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    size: Vec2,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let t = if enabled { lit(ui, &response, hovered) } else { 0.0 };
    let fill = if pressed {
        theme::mix(theme.hover, theme.text, 0.08)
    } else {
        theme::mix(theme.raised, theme.hover, t)
    };
    ui.painter().rect(
        rect,
        Rounding::same(RADIUS_CONTROL),
        fill,
        Stroke::new(1.0_f32, theme.hairline),
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::sans(11.5),
        if enabled { theme.text } else { theme.faint },
    );
    response
}

/// On/off switch: the only control that animates.
pub fn toggle(ui: &mut Ui, theme: &Theme, on: &mut bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(34.0, 20.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let track = Rect::from_center_size(rect.center(), Vec2::new(34.0, 20.0));
    let painter = ui.painter();
    painter.rect_filled(
        track,
        Rounding::same(10.0),
        theme::mix(if *on { theme.accent } else { theme.raised }, theme.accent, t),
    );
    if t < 0.99 {
        painter.rect_stroke(
            track,
            Rounding::same(10.0),
            Stroke::new(1.0_f32, theme.hairline),
        );
    }
    let knob_x = egui::lerp((track.left() + 10.0)..=(track.right() - 10.0), t);
    painter.circle_filled(
        egui::Pos2::new(knob_x, track.center().y),
        7.0,
        theme::mix(theme.bg, theme.accent_text, t),
    );
    response
}

/// Numeric stepper: minus, the value, plus.
pub fn stepper(
    ui: &mut Ui,
    theme: &Theme,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
) -> bool {
    // Fixed width and its own left-to-right child, so it never mirrors.
    let (rect, _) = ui.allocate_exact_size(Vec2::new(96.0, 28.0), Sense::hover());
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let ui = &mut inner;
    let mut changed = false;
    if icon_button(ui, theme, Icon::Minus, "Smaller", *value > *range.start()).clicked() {
        *value = (*value - step).clamp(*range.start(), *range.end());
        changed = true;
    }
    ui.allocate_ui_with_layout(
        Vec2::new(40.0, 28.0),
        Layout::centered_and_justified(egui::Direction::LeftToRight),
        |ui| {
            ui.label(
                egui::RichText::new(format!("{value:.1}"))
                    .font(theme::mono(10.5))
                    .color(theme.text),
            );
        },
    );
    if icon_button(ui, theme, Icon::Plus, "Larger", *value < *range.end()).clicked() {
        *value = (*value + step).clamp(*range.start(), *range.end());
        changed = true;
    }
    changed
}

/// Section label: uppercase, small, and tracked out so it reads as a heading
/// rather than squeezed text.
pub fn overline(ui: &mut Ui, theme: &Theme, text: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &text.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: theme::label_font(),
            color: theme.faint,
            extra_letter_spacing: 0.65,
            ..Default::default()
        },
    );
    let galley = ui.fonts(|f| f.layout_job(job));
    ui.add(egui::Label::new(galley).selectable(false));
}

/// Keyboard shortcut shown as a key cap.
pub fn keycap(ui: &mut Ui, theme: &Theme, keys: &str) {
    let font: FontId = theme::mono(9.5);
    let galley = ui.painter().layout_no_wrap(keys.to_owned(), font, theme.muted);
    let size = galley.size() + Vec2::new(10.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect(rect, Rounding::same(RADIUS_CHIP), theme.raised, Stroke::new(1.0_f32, theme.hairline));
    ui.painter().galley(rect.min + Vec2::new(5.0, 2.0), galley, theme.muted);
}

/// Small status chip: a dot plus a word, no border.
pub fn status_dot(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.0, color);
}
