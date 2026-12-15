use crate::app::App;
use crate::expr::DeclTy;
use crate::prog;
use crate::theme::{self, Theme};
use egui::{
    Align2, Color32, FontId, Galley, Id, Key, Margin, Modifiers, Order, Pos2, Rect, Rounding,
    ScrollArea, Sense, Shape, Stroke, TextEdit, TextFormat, Ui, Vec2,
    text::{CCursor, CCursorRange, LayoutJob},
    text_edit::TextEditState,
};
use std::sync::Arc;

const KEYWORDS: &[&str] = &[
    "if",
    "then",
    "else",
    "elseif",
    "endif",
    "while",
    "endwhile",
    "for",
    "to",
    "step",
    "next",
    "endfor",
    "newline",
    "output",
    "print",
    "display",
    "prompt",
    "input",
    "read",
    "declare",
    "set",
    "calculate",
    "and",
    "or",
    "not",
    "true",
    "false",
    "start",
    "end",
    "integer",
    "real",
    "string",
    "boolean",
];

const BUILTINS: &[&str] = &["abs", "floor", "ceil", "round", "sqrt", "min", "max", "len"];

/// Every word the language accepts, with a short kind shown in the popup.
const COMPLETIONS: &[(&str, &str)] = &[
    ("Start", "block"),
    ("End", "term"),
    ("Declare", "statement"),
    ("Set", "statement"),
    ("Display", "statement"),
    ("Prompt", "statement"),
    ("Read", "statement"),
    ("Input", "statement"),
    ("Output", "statement"),
    ("Calculate", "statement"),
    ("If", "block"),
    ("Else If", "block"),
    ("Else", "block"),
    ("EndIf", "term"),
    ("While", "block"),
    ("EndWhile", "term"),
    ("For", "block"),
    ("EndFor", "term"),
    ("Next", "term"),
    ("Integer", "type"),
    ("Real", "type"),
    ("String", "type"),
    ("Boolean", "type"),
    ("And", "operator"),
    ("Or", "operator"),
    ("Not", "operator"),
    ("True", "value"),
    ("False", "value"),
    ("To", "keyword"),
    ("Step", "keyword"),
    ("Newline", "keyword"),
    ("Abs", "function"),
    ("Floor", "function"),
    ("Ceil", "function"),
    ("Round", "function"),
    ("Sqrt", "function"),
    ("Min", "function"),
    ("Max", "function"),
    ("Len", "function"),
];

#[derive(Clone, Debug)]
pub struct Completion {
    start: usize,
    end: usize,
    items: Vec<Offer>,
    selected: usize,
}

#[derive(Clone, Debug)]
struct Offer {
    text: String,
    detail: &'static str,
}

struct RawOutput {
    changed: bool,
    cursor: Option<usize>,
    focused: bool,
    caret: Pos2,
    caret_height: f32,
    has_selection: bool,
}

/// The caret glides between positions and fades softly instead of hard-blinking.
pub struct SmoothCaret {
    pos: Pos2,
    height: f32,
    blink: f32,
    index: usize,
}

#[derive(Clone, Copy)]
struct SynPalette {
    keyword: Color32,
    string: Color32,
    number: Color32,
    builtin: Color32,
    comment: Color32,
    text: Color32,
    punct: Color32,
}

impl App {
    pub fn editor_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        self.main_rect = ui.max_rect();
        let types = source_types(&self.source);
        let card = ui.available_rect_before_wrap();
        if card.height() < 80.0 {
            return;
        }
        let numbers = self.settings.show_line_numbers;
        let gutter_width = 52.0;
        let painter = ui.painter();
        painter.rect(card, Rounding::ZERO, theme.panel, Stroke::NONE);
        if numbers {
            // The gutter is a tint of the page, not a second surface.
            let strip = Rect::from_min_max(
                card.min,
                Pos2::new(card.left() + gutter_width, card.bottom()),
            );
            // A tint of the page, not of the ink: tinting with text flips the
            // gutter brighter than the paper in Graphite.
            painter.rect_filled(strip, Rounding::ZERO, theme::mix(theme.panel, theme.bg, 0.55));
        }

        let font = if self.custom_font_name.is_some() {
            theme::editor_mono(self.settings.editor_font)
        } else {
            theme::mono(self.settings.editor_font)
        };
        let active = self.machine.as_ref().and_then(|m| m.active_line);
        let error = self.machine.as_ref().and_then(|m| m.error_line);
        let problem_line = self.problem.as_ref().map(|p| p.line);
        // The line to mark: a parse problem, or the line a run stopped on.
        let diagnostic: Option<(usize, String)> = match (&self.problem, &self.machine) {
            (Some(p), _) => Some((p.line, first_sentence(&p.message))),
            (None, Some(m)) if m.status == crate::interp::Status::Error => {
                m.error_line.map(|line| {
                    let prefix = format!("Line {line}: ");
                    let message = m
                        .console
                        .iter()
                        .rev()
                        .find(|l| l.kind == crate::interp::LineKind::Error)
                        .map(|l| l.text.clone())
                        .unwrap_or_default();
                    (
                        line,
                        first_sentence(message.strip_prefix(&prefix).unwrap_or(&message)),
                    )
                })
            }
            _ => None,
        };
        let marked_line = error.or(problem_line);
        let palette = palette_for(theme);
        let font_for_layout = font.clone();
        let mut layouter = move |ui: &Ui, text: &str, wrap_width: f32| {
            layout_source(ui, text, font_for_layout.clone(), palette, wrap_width)
        };

        let editor_id = Id::new("source_editor");
        let left_margin = if numbers {
            gutter_width + 14.0
        } else {
            20.0
        };
        let rows = self.line_count() + 2;
        let request_focus = std::mem::take(&mut self.focus_editor);
        let focused = ui.memory(|m| m.has_focus(editor_id));
        let mut accepted_now = false;
        let mut close = false;
        let mut accept = false;

        if focused {
            if ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Space)) {
                self.force_completion = true;
            }
            if let Some(c) = self.completion.as_mut() {
                let len = c.items.len().max(1);
                ui.input_mut(|i| {
                    if i.consume_key(Modifiers::NONE, Key::Escape) {
                        close = true;
                    }
                    // Tab walks the list, Shift+Tab walks back, Enter takes the pick.
                    // Plain arrows stay with the caret so the editor never traps them.
                    if i.consume_key(Modifiers::NONE, Key::Tab) {
                        c.selected = (c.selected + 1) % len;
                    }
                    if i.consume_key(Modifiers::SHIFT, Key::Tab) {
                        c.selected = c.selected.checked_sub(1).unwrap_or(len - 1);
                    }
                    if i.consume_key(Modifiers::NONE, Key::Enter) {
                        accept = true;
                    }
                });
            }
        }
        if close {
            self.completion = None;
            self.force_completion = false;
        }
        if accept && !close {
            if let Some(c) = self.completion.take() {
                if let Some(item) = c.items.get(c.selected) {
                    self.apply_completion(ui.ctx(), editor_id, c.start, c.end, &item.text);
                    accepted_now = true;
                }
            }
        }

        let enter = ui.input(|i| {
            i.key_pressed(Key::Enter) && !i.modifiers.shift && !i.modifiers.ctrl && !i.modifiers.alt
        });
        let before_source = self.source.clone();
        let mut output = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_min_height((card.height() - 4.0).max(40.0));
                // Shapes added here are painted under the text that follows.
                let band_active = ui.painter().add(Shape::Noop);
                let band_error = ui.painter().add(Shape::Noop);
                let out = ui
                    .scope(|ui| {
                        // The placeholder is only a hint, so keep it far fainter than real code.
                        ui.visuals_mut().override_text_color = Some(theme.faint);
                        // The stock hard-blinking caret is replaced by the smooth one below.
                        ui.visuals_mut().text_cursor.stroke = Stroke::NONE;
                        ui.visuals_mut().text_cursor.preview = false;
                        TextEdit::multiline(&mut self.source)
                            .id(editor_id)
                            .font(font.clone())
                            .margin(Margin {
                                left: left_margin,
                                right: 20.0,
                                top: 14.0,
                                bottom: 20.0,
                            })
                            .desired_width(f32::INFINITY)
                            .desired_rows(rows)
                            .frame(false)
                            .lock_focus(true)
                            .hint_text("Output \"Hello, world!\"")
                            .layouter(&mut layouter)
                            .show(ui)
                    })
                    .inner;
                if request_focus {
                    out.response.request_focus();
                }
                draw_gutter(
                    ui,
                    &out,
                    theme,
                    numbers,
                    &font,
                    card.left(),
                    active,
                    error,
                    problem_line,
                );
                draw_bands(
                    ui,
                    &out,
                    theme,
                    card,
                    active,
                    marked_line,
                    band_active,
                    band_error,
                );
                if let Some((line, message)) = &diagnostic {
                    draw_diagnostic(ui, &out, theme, card, &self.source, &font, *line, message);
                }
                let cursor = out.cursor_range.map(|r| r.primary.ccursor.index);
                let caret_rect = cursor.map(|i| out.galley.pos_from_ccursor(CCursor::new(i)));
                let caret = caret_rect
                    .map(|r| r.min + out.galley_pos.to_vec2())
                    .unwrap_or(out.galley_pos);
                // An empty document has a zero-height row, so take the line height from the font.
                let caret_height = ui.fonts(|f| f.row_height(&font));
                let has_selection = out
                    .cursor_range
                    .map(|r| r.primary.ccursor.index != r.secondary.ccursor.index)
                    .unwrap_or(false);
                output = Some(RawOutput {
                    changed: out.response.changed(),
                    cursor,
                    focused: out.response.has_focus(),
                    caret,
                    caret_height,
                    has_selection,
                });
            });

        let painter = ui.painter();
        if numbers {
            painter.vline(
                card.left() + gutter_width + 0.5,
                card.y_range(),
                Stroke::new(1.0_f32, theme.hairline),
            );
        }
        let Some(raw) = output else { return };
        let mut cursor = raw.cursor;
        let mut suppress = false;
        let mut pair_adjusted = false;
        if raw.changed {
            let mut adjusted = false;
            if !enter && raw.focused {
                if let Some(index) = cursor {
                    if let Some((fixed, next)) = auto_close_pair(&before_source, &self.source, index) {
                        self.source = fixed;
                        cursor = Some(next);
                        adjusted = true;
                    }
                }
            }
            pair_adjusted = adjusted;
            if !adjusted && enter && raw.focused && self.completion.is_none() {
                if let Some(index) = cursor {
                    if let Some(next) = self.auto_format_after_enter(index) {
                        cursor = Some(next);
                        suppress = true;
                    }
                }
            }
            self.source_changed();
        }
        if let Some(index) = cursor {
            self.cursor = line_col(&self.source, index);
        } else if self.cursor.0 > self.line_count() {
            self.cursor = (self.line_count(), 1);
        }
        if suppress || pair_adjusted {
            if let Some(index) = cursor {
                set_editor_cursor(ui.ctx(), editor_id, index);
            }
        }
        self.draw_smooth_caret(ui, &raw, card, theme);

        if !raw.focused || accepted_now || suppress {
            self.completion = None;
            return;
        }
        let Some(index) = cursor else {
            self.completion = None;
            return;
        };
        let Some((start, end, prefix, in_string)) = prefix_at(&self.source, index) else {
            self.completion = None;
            return;
        };
        if prefix.is_empty() && !in_string && !self.force_completion {
            self.completion = None;
            return;
        }
        if !prefix.is_empty() {
            self.force_completion = false;
        }
        let offers = if in_string {
            string_offers(&prefix, &self.source)
        } else {
            completion_offers(&prefix, &types)
        };
        let exact_only = offers.len() == 1 && offers[0].text.eq_ignore_ascii_case(&prefix);
        if offers.is_empty() || exact_only {
            self.completion = None;
            return;
        }
        let selected = self
            .completion
            .as_ref()
            .filter(|c| c.start == start && c.end == end)
            .map(|c| c.selected.min(offers.len() - 1))
            .unwrap_or(0);
        let width = 244.0;
        let pos = Pos2::new(
            raw.caret
                .x
                .min(ui.ctx().screen_rect().right() - width - 14.0)
                .max(8.0),
            raw.caret.y + 4.0,
        );
        let clicked = egui::Area::new(Id::new("autocomplete"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .constrain(true)
            .show(ui.ctx(), |ui| {
                theme
                    .card()
                    .inner_margin(Margin {
                        left: 4.0,
                        right: 4.0,
                        top: 4.0,
                        bottom: 4.0,
                    })
                    .show(ui, |ui| {
                        ui.set_min_width(width);
                        let mut clicked = None;
                        for (i, item) in offers.iter().enumerate() {
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(width, 23.0), Sense::click());
                            if i == selected {
                                ui.painter()
                                    .rect_filled(rect, Rounding::same(5.0), theme.hover);
                            } else if resp.hovered() {
                                ui.painter()
                                    .rect_filled(rect, Rounding::same(5.0), theme.raised);
                            }
                            ui.painter().text(
                                rect.left_center() + Vec2::new(9.0, 0.0),
                                Align2::LEFT_CENTER,
                                &item.text,
                                theme::mono(11.5),
                                if i == selected {
                                    theme.accent
                                } else {
                                    theme.text
                                },
                            );
                            ui.painter().text(
                                rect.right_center() - Vec2::new(9.0, 0.0),
                                Align2::RIGHT_CENTER,
                                item.detail,
                                theme::sans(9.0),
                                theme.faint,
                            );
                            if resp.clicked() {
                                clicked = Some(i);
                            }
                        }
                        clicked
                    })
                    .inner
            })
            .inner;

        if let Some(i) = clicked {
            if let Some(item) = offers.get(i) {
                self.apply_completion(ui.ctx(), editor_id, start, end, &item.text);
            }
            self.completion = None;
        } else {
            self.completion = Some(Completion {
                start,
                end,
                items: offers,
                selected,
            });
        }
    }

    fn apply_completion(
        &mut self,
        ctx: &egui::Context,
        id: Id,
        start: usize,
        end: usize,
        text: &str,
    ) {
        let start_byte = char_to_byte(&self.source, start);
        let end_byte = char_to_byte(&self.source, end);
        if start_byte > end_byte || end_byte > self.source.len() {
            return;
        }
        self.source.replace_range(start_byte..end_byte, text);
        let cursor = start + text.chars().count();
        set_editor_cursor(ctx, id, cursor);
        self.source_changed();
        self.focus_editor = true;
    }

    fn draw_smooth_caret(&mut self, ui: &Ui, raw: &RawOutput, card: Rect, theme: &Theme) {
        let Some(index) = raw.cursor else {
            self.caret = None;
            return;
        };
        let ctx = ui.ctx();
        if !raw.focused || raw.has_selection || !ctx.input(|i| i.focused) {
            self.caret = None;
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
        let target = raw.caret;
        let height = raw.caret_height.max(10.0);
        let caret = self.caret.get_or_insert(SmoothCaret {
            pos: target,
            height,
            blink: 0.0,
            index,
        });
        if caret.index != index {
            caret.index = index;
            caret.blink = 0.0;
        }

        // Exponential glide: quick to start, soft to settle, never a jump.
        let glide = 1.0 - (-dt / 0.035).exp();
        caret.pos.x += (target.x - caret.pos.x) * glide;
        caret.pos.y += (target.y - caret.pos.y) * glide;
        caret.height += (height - caret.height) * glide;
        let moving = (target - caret.pos).length() > 0.15;
        if !moving {
            caret.pos = target;
            caret.height = height;
        }

        caret.blink += dt;
        // A soft breath: fully solid, fading to 30% and back (not an on/off blink).
        let period = 1.06_f32;
        let phase = (caret.blink % period) / period;
        let triangle = if phase < 0.5 {
            phase * 2.0
        } else {
            (1.0 - phase) * 2.0
        };
        let eased = triangle * triangle * (3.0 - 2.0 * triangle);
        let alpha = if moving {
            255
        } else {
            ((0.3 + 0.7 * eased) * 255.0) as u8
        };

        let rect = Rect::from_min_size(
            Pos2::new(caret.pos.x, caret.pos.y),
            Vec2::new(1.8, caret.height),
        );
        ui.painter().with_clip_rect(card).rect_filled(
            rect,
            Rounding::same(1.0),
            theme::alpha(theme.text, alpha),
        );
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    fn auto_format_after_enter(&mut self, cursor: usize) -> Option<usize> {
        let (source, next) = auto_format(&self.source, cursor)?;
        self.source = source;
        Some(next)
    }

    pub(crate) fn type_hint(
        &self,
        types: &[(String, &'static str)],
    ) -> Option<(String, &'static str)> {
        let word = word_at(&self.source, self.cursor.0, self.cursor.1)?;
        let ty = self
            .machine
            .as_ref()
            .and_then(|m| {
                m.types
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(&word))
                    .map(|(_, t)| t.label())
            })
            .or_else(|| {
                types
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(&word))
                    .map(|(_, t)| *t)
            })
            .filter(|t| !t.is_empty())?;
        Some((word, ty))
    }

}

fn draw_gutter(
    ui: &Ui,
    out: &egui::text_edit::TextEditOutput,
    theme: &Theme,
    numbers: bool,
    font: &FontId,
    gutter_left: f32,
    active: Option<usize>,
    error: Option<usize>,
    problem: Option<usize>,
) {
    if !numbers {
        return;
    }
    let painter = ui.painter();
    let clip = ui.clip_rect();
    let rows = &out.galley.rows;
    let number_font = FontId::new((font.size * 0.78).clamp(9.0, 14.0), font.family.clone());
    let x = out.galley_pos.x - 27.0;
    // Anchor the line marker in the gutter, never over the first character.
    let bar_x = gutter_left + 8.0;
    let mut line_no = 1usize;
    let mut drawn = 0usize;

    for row in rows {
        let row_h = row.rect.height().max(1.0);
        let y = out.galley_pos.y + row.rect.center().y;
        if line_no != drawn {
            let is_active = Some(line_no) == active;
            let is_error = Some(line_no) == error || Some(line_no) == problem;
            let color = if is_active {
                theme.accent
            } else if is_error {
                theme.error
            } else {
                theme.faint
            };
            if y > clip.top() - row_h && y < clip.bottom() + row_h {
                painter.text(
                    Pos2::new(x, y),
                    Align2::RIGHT_CENTER,
                    line_no.to_string(),
                    number_font.clone(),
                    color,
                );
                if is_active || is_error {
                    let bar = Rect::from_min_size(
                        Pos2::new(bar_x, y - row_h * 0.5 + 1.0),
                        Vec2::new(2.5, row_h - 2.0),
                    );
                    painter.rect_filled(bar, Rounding::same(1.5), color);
                }
            }
            drawn = line_no;
        }
        if row.ends_with_newline {
            line_no += 1;
        }
    }
}

/// Draws the VS Code style error marker: a squiggle under the line and its message beside it.
fn draw_diagnostic(
    ui: &Ui,
    out: &egui::text_edit::TextEditOutput,
    theme: &Theme,
    card: Rect,
    source: &str,
    font: &FontId,
    line: usize,
    message: &str,
) {
    let Some((start, end)) = line_text_range(source, line) else {
        return;
    };
    let painter = ui.painter().with_clip_rect(card);
    let from = out.galley.pos_from_ccursor(CCursor::new(start));
    let to = out.galley.pos_from_ccursor(CCursor::new(end));
    let origin = out.galley_pos;

    // Wavy underline beneath the text of the line.
    if (to.min.y - from.min.y).abs() < 0.5 {
        let y = origin.y + from.max.y - 2.0;
        let x0 = origin.x + from.min.x;
        let x1 = (origin.x + to.min.x).max(x0 + 6.0);
        let mut points = Vec::new();
        let mut x = x0;
        while x <= x1 {
            points.push(Pos2::new(x, y + (x * 2.4).sin() * 1.1));
            x += 2.0;
        }
        painter.add(Shape::line(points, Stroke::new(1.2_f32, theme.error)));
    }

    // The message sits after the line, pulled left when needed so it stays readable.
    let galley = painter.layout_no_wrap(
        message.to_owned(),
        FontId::new(11.0, font.family.clone()),
        theme::alpha(theme.error, 205),
    );
    let desired = origin.x + to.max.x + 22.0;
    let x = desired
        .min(card.right() - galley.size().x - 10.0)
        .max(origin.x + 8.0);
    painter.galley(Pos2::new(x, origin.y + from.min.y), galley, theme.error);
}

fn first_sentence(text: &str) -> String {
    let end = text.find(". ").map(|i| i + 1).unwrap_or(text.len());
    text[..end].trim().to_string()
}

/// Character range of a line's text, without its indentation or trailing spaces.
fn line_text_range(source: &str, line: usize) -> Option<(usize, usize)> {
    let mut index = 0usize;
    for (n, text) in source.split('\n').enumerate() {
        if n + 1 == line {
            let lead = text.chars().take_while(|c| c.is_whitespace()).count();
            let len = text.trim_end().chars().count();
            return Some((index + lead, index + len.max(lead)));
        }
        index += text.chars().count() + 1;
    }
    None
}

fn palette_for(theme: &Theme) -> SynPalette {
    SynPalette {
        keyword: theme.accent,
        string: theme.syn_string,
        number: theme.syn_number,
        builtin: theme.syn_builtin,
        comment: theme.faint,
        text: theme.text,
        punct: theme.muted,
    }
}

/// Paints the active step and the failing line as full-width bands behind the code.
fn draw_bands(
    ui: &Ui,
    out: &egui::text_edit::TextEditOutput,
    theme: &Theme,
    card: Rect,
    active: Option<usize>,
    error: Option<usize>,
    active_idx: egui::layers::ShapeIdx,
    error_idx: egui::layers::ShapeIdx,
) {
    let mut active_shapes: Vec<Shape> = Vec::new();
    let mut error_shapes: Vec<Shape> = Vec::new();
    let mut line_no = 1usize;

    for row in &out.galley.rows {
        let rect = row.rect.translate(out.galley_pos.to_vec2());
        let band = Rect::from_min_max(
            Pos2::new(card.left() + 4.0, rect.top()),
            Pos2::new(card.right() - 4.0, rect.bottom()),
        );
        if Some(line_no) == error {
            error_shapes.push(Shape::rect_filled(
                band,
                Rounding::same(3.0),
                theme::alpha(theme.error, 26),
            ));
        } else if Some(line_no) == active {
            // Paper's accent is dark, so the same alpha would read as almost nothing there.
            let alpha = if theme.mode == crate::theme::Mode::Paper {
                42
            } else {
                26
            };
            active_shapes.push(Shape::rect_filled(
                band,
                Rounding::same(3.0),
                theme::alpha(theme.accent, alpha),
            ));
        }
        if row.ends_with_newline {
            line_no += 1;
        }
    }

    let painter = ui.painter();
    painter.set(active_idx, Shape::Vec(active_shapes));
    painter.set(error_idx, Shape::Vec(error_shapes));
}

/// One line split into coloured runs, using the editor's syntax rules.
fn line_runs(line: &str, p: &SynPalette) -> Vec<(String, Color32)> {
    let mut runs: Vec<(String, Color32)> = Vec::new();
    let mut i = 0usize;
    while i < line.len() {
        let ch = line[i..].chars().next().unwrap();
        if line[i..].starts_with("//") {
            runs.push((line[i..].to_string(), p.comment));
            break;
        }
        if ch == '"' || ch == '\'' {
            let quote = ch;
            let mut end = i + 1;
            while end < line.len() {
                let c = line[end..].chars().next().unwrap();
                end += c.len_utf8();
                if c == quote {
                    break;
                }
            }
            runs.push((line[i..end].to_string(), p.string));
            i = end;
            continue;
        }
        if ch.is_ascii_digit() {
            let mut end = i;
            let mut dot = false;
            while end < line.len() {
                let c = line[end..].chars().next().unwrap();
                if c.is_ascii_digit() {
                    end += 1;
                } else if c == '.' && !dot {
                    dot = true;
                    end += 1;
                } else {
                    break;
                }
            }
            runs.push((line[i..end].to_string(), p.number));
            i = end;
            continue;
        }
        if ch.is_alphabetic() || ch == '_' {
            let mut end = i;
            while end < line.len() {
                let c = line[end..].chars().next().unwrap();
                if c.is_alphanumeric() || c == '_' {
                    end += c.len_utf8();
                } else {
                    break;
                }
            }
            let word = &line[i..end];
            let lower = word.to_ascii_lowercase();
            let color = if KEYWORDS.contains(&lower.as_str()) {
                p.keyword
            } else if BUILTINS.contains(&lower.as_str()) {
                p.builtin
            } else {
                p.text
            };
            runs.push((word.to_string(), color));
            i = end;
            continue;
        }
        let end = i + ch.len_utf8();
        runs.push((line[i..end].to_string(), p.punct));
        i = end;
    }
    runs
}

/// Coloured runs for one line, for drawing outside the editor (PDF export).
pub(crate) fn line_colors(line: &str, theme: &Theme) -> Vec<(String, Color32)> {
    line_runs(line, &palette_for(theme))
}

fn layout_source(
    ui: &Ui,
    text: &str,
    font: FontId,
    palette: SynPalette,
    wrap_width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let lines: Vec<&str> = text.split('\n').collect();
    let last = lines.len().saturating_sub(1);

    for (index, line) in lines.iter().enumerate() {
        for (run, color) in line_runs(line, &palette) {
            job.append(
                &run,
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color,
                    ..Default::default()
                },
            );
        }
        if index < last {
            job.append(
                "\n",
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    ..Default::default()
                },
            );
        }
    }

    ui.fonts(|f| f.layout_job(job))
}

fn line_col(text: &str, char_index: usize) -> (usize, usize) {
    let mut line = 1;
    let mut col = 1;
    for (i, ch) in text.chars().enumerate() {
        if i >= char_index {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

fn char_to_byte(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map(|(i, _)| i)
        .unwrap_or(text.len())
}

fn set_editor_cursor(ctx: &egui::Context, id: Id, index: usize) {
    if let Some(mut state) = TextEditState::load(ctx, id) {
        state
            .cursor
            .set_char_range(Some(CCursorRange::one(CCursor::new(index))));
        state.store(ctx, id);
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The word being typed at the cursor, plus the range completion should replace.
/// The last flag is true when the cursor sits inside a string literal.
fn prefix_at(source: &str, cursor: usize) -> Option<(usize, usize, String, bool)> {
    let byte = char_to_byte(source, cursor);
    let line_start = source[..byte].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let before = &source[line_start..byte];
    let mut quote: Option<(char, usize)> = None;
    for (i, ch) in before.char_indices() {
        match quote {
            Some((q, _)) => {
                if ch == q {
                    quote = None;
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    quote = Some((ch, i));
                } else if ch == '/' && before[i..].starts_with("//") {
                    return None;
                }
            }
        }
    }
    if let Some((quote, open)) = quote {
        // Inside a string: offer the other literals already used in this program.
        let body = &before[open + quote.len_utf8()..];
        let start = cursor - body.chars().count();
        return Some((start, cursor, body.to_string(), true));
    }
    let start_byte = before
        .char_indices()
        .rev()
        .find(|(_, c)| !is_word_char(*c))
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    let prefix = &before[start_byte..];
    let after = &source[byte..];
    let end_extra: usize = after
        .chars()
        .take_while(|c| is_word_char(*c))
        .map(|c| c.len_utf8())
        .sum();
    let start = cursor - prefix.chars().count();
    let end = cursor + after[..end_extra].chars().count();
    Some((start, end, prefix.to_string(), false))
}

fn string_literals(source: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut quote = None;
    let mut current = String::new();
    for ch in source.chars() {
        match quote {
            Some(q) => {
                if ch == q {
                    if !current.trim().is_empty() {
                        out.push(current.clone());
                    }
                    current.clear();
                    quote = None;
                } else if ch == '\n' {
                    current.clear();
                    quote = None;
                } else {
                    current.push(ch);
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                    current.clear();
                }
            }
        }
    }
    out
}

fn string_offers(prefix: &str, source: &str) -> Vec<Offer> {
    let lower = prefix.to_ascii_lowercase();
    let mut out: Vec<Offer> = Vec::new();
    for text in string_literals(source) {
        if text.to_ascii_lowercase().starts_with(&lower)
            && !out.iter().any(|o| o.text.eq_ignore_ascii_case(&text))
        {
            out.push(Offer {
                text,
                detail: "text",
            });
        }
    }
    out.truncate(8);
    out
}

fn completion_offers(prefix: &str, types: &[(String, &'static str)]) -> Vec<Offer> {
    let prefix = prefix.to_ascii_lowercase();
    let mut out: Vec<Offer> = Vec::new();
    for (text, detail) in COMPLETIONS {
        if text.to_ascii_lowercase().starts_with(&prefix) {
            out.push(Offer {
                text: (*text).to_string(),
                detail,
            });
        }
    }
    for (name, ty) in types {
        if name.to_ascii_lowercase().starts_with(&prefix)
            && !out.iter().any(|o| o.text.eq_ignore_ascii_case(name))
        {
            out.push(Offer {
                text: name.clone(),
                detail: if ty.is_empty() { "variable" } else { ty },
            });
        }
    }
    out.truncate(8);
    out
}

/// Enter after an opener adds its body indent and closing line; other lines keep their indent.
fn insert_at(text: &str, index: usize, add: &str) -> String {
    let byte = char_to_byte(text, index);
    let mut out = String::with_capacity(text.len() + add.len());
    out.push_str(&text[..byte]);
    out.push_str(add);
    out.push_str(&text[byte..]);
    out
}

/// Adds the closing partner when the user types "(" or a quote, and steps over
/// a closing character that is already in the text. Returns the new text and
/// the new cursor position.
fn auto_close_pair(before: &str, after: &str, cursor: usize) -> Option<(String, usize)> {
    let b_len = before.chars().count();
    let a_len = after.chars().count();
    if a_len != b_len + 1 || cursor == 0 || cursor > a_len {
        return None;
    }
    let inserted = cursor - 1;
    let byte = char_to_byte(after, inserted);
    if after[..byte] != before[..char_to_byte(before, inserted)]
        || after[char_to_byte(after, cursor)..] != before[char_to_byte(before, inserted)..]
    {
        return None;
    }
    let ch = after[byte..].chars().next()?;
    let next = after[char_to_byte(after, cursor)..].chars().next();
    match ch {
        '(' => {
            if next == Some(')') {
                return None;
            }
            Some((insert_at(after, cursor, ")"), cursor))
        }
        ')' => {
            if next != Some(')') {
                return None;
            }
            // Drop the typed copy and step over the one already there.
            let end = char_to_byte(after, cursor);
            let mut fixed = String::with_capacity(after.len());
            fixed.push_str(&after[..byte]);
            fixed.push_str(&after[end..]);
            Some((fixed, cursor))
        }
        '"' | '\'' => {
            let line_start = after[..byte].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let open = after[line_start..byte].chars().filter(|&c| c == ch).count() % 2 == 1;
            if open {
                // Closing a string: step over the quote if it is already there.
                if next == Some(ch) {
                    Some((after.to_string(), cursor + 1))
                } else {
                    None
                }
            } else if next == Some(ch) {
                None
            } else {
                Some((insert_at(after, cursor, &ch.to_string()), cursor))
            }
        }
        _ => None,
    }
}

fn auto_format(source: &str, cursor: usize) -> Option<(String, usize)> {
    let byte = char_to_byte(source, cursor);
    if byte == 0 || source.as_bytes().get(byte - 1) != Some(&b'\n') {
        return None;
    }
    let rest = &source[byte..];
    if !rest.lines().next().unwrap_or("").trim().is_empty() {
        return None;
    }
    let before = &source[..byte - 1];
    let line_start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let prev = &before[line_start..];
    if prev.trim().is_empty() {
        return None;
    }
    let indent_len = prev.len() - prev.trim_start_matches([' ', '\t']).len();
    let indent = &prev[..indent_len];
    let unit = if indent.contains('\t') || indent.is_empty() {
        "\t"
    } else {
        "    "
    };
    let first = prev
        .trim_start()
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    let (body, terminator) = match first.as_str() {
        "start" => (true, Some("End")),
        "if" => (true, Some("EndIf")),
        "while" => (true, Some("EndWhile")),
        "for" => (true, Some("EndFor")),
        "else" | "elseif" => (true, None),
        "end" | "endif" | "endwhile" | "endfor" | "next" => (false, None),
        _ => (false, None),
    };

    let (insert, advance) = if body {
        let body_indent = format!("{indent}{unit}");
        let advance = body_indent.chars().count();
        let insert = match terminator {
            Some(term) => {
                let already = rest
                    .split('\n')
                    .nth(1)
                    .map(|l| l.trim().eq_ignore_ascii_case(term))
                    .unwrap_or(false);
                if already {
                    body_indent
                } else {
                    format!("{body_indent}\n{indent}{term}")
                }
            }
            None => body_indent,
        };
        (insert, advance)
    } else if first == "end"
        || first == "endif"
        || first == "endwhile"
        || first == "endfor"
        || first == "next"
    {
        let insert = indent.strip_suffix(unit).unwrap_or(indent).to_string();
        let advance = insert.chars().count();
        (insert, advance)
    } else {
        (indent.to_string(), indent.chars().count())
    };

    if insert.is_empty() {
        return None;
    }
    let mut out = source.to_string();
    out.insert_str(byte, &insert);
    Some((out, cursor + advance))
}

fn word_at(source: &str, line_no: usize, col: usize) -> Option<String> {
    let line = source.lines().nth(line_no.saturating_sub(1))?;
    let chars: Vec<char> = line.chars().collect();
    let mut i = col.saturating_sub(1).min(chars.len());
    if i > 0 && (i == chars.len() || !is_word_char(chars[i])) && is_word_char(chars[i - 1]) {
        i -= 1;
    }
    if i >= chars.len() || !is_word_char(chars[i]) {
        return None;
    }
    let mut start = i;
    while start > 0 && is_word_char(chars[start - 1]) {
        start -= 1;
    }
    let mut end = i;
    while end < chars.len() && is_word_char(chars[end]) {
        end += 1;
    }
    Some(chars[start..end].iter().collect())
}

fn put_type(map: &mut Vec<(String, &'static str)>, name: &str, ty: Option<&'static str>) {
    if !crate::expr::is_identifier(name) {
        return;
    }
    if let Some((_, existing)) = map.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
        if existing.is_empty() {
            if let Some(ty) = ty {
                *existing = ty;
            }
        }
    } else {
        map.push((name.to_string(), ty.unwrap_or("")));
    }
}

fn infer_type(rhs: &str) -> Option<&'static str> {
    let rhs = rhs.trim();
    let lower = rhs.to_ascii_lowercase();
    if lower == "true" || lower == "false" {
        return Some("Boolean");
    }
    if rhs.starts_with('"') || rhs.starts_with('\'') {
        return Some("String");
    }
    if rhs.chars().next().is_some_and(|c| c.is_ascii_digit()) || rhs.starts_with('-') {
        return Some("Number");
    }
    if lower.starts_with("not ")
        || lower.contains(" and ")
        || lower.contains(" or ")
        || rhs.contains("==")
        || rhs.contains("<>")
        || rhs.contains("!=")
        || rhs.contains(">=")
        || rhs.contains("<=")
        || rhs.contains('>')
        || rhs.contains('<')
    {
        return Some("Boolean");
    }
    if rhs.contains('&') || rhs.contains('"') || rhs.contains('\'') {
        return Some("String");
    }
    if rhs.contains('+')
        || rhs.contains('-')
        || rhs.contains('*')
        || rhs.contains('/')
        || rhs.contains('%')
        || rhs.contains('^')
    {
        return Some("Number");
    }
    None
}

fn record_declaration(rest: &str, map: &mut Vec<(String, &'static str)>) {
    let mut rest = rest.trim();
    let mut ty = None;
    if let Some(first) = rest.split_whitespace().next() {
        if let Some(found) = DeclTy::from_name(first) {
            ty = Some(found.label());
            rest = rest[first.len()..].trim_start();
        }
    }
    if let Some(eq) = rest.find('=') {
        let name = rest[..eq].trim();
        let rhs = rest[eq + 1..].trim();
        put_type(map, name, ty.or_else(|| infer_type(rhs)));
    } else {
        for name in rest.split(|c: char| c == ',' || c.is_whitespace()) {
            let name = name.trim();
            if !name.is_empty() {
                put_type(map, name, ty);
            }
        }
    }
}

fn record_for(rest: &str, map: &mut Vec<(String, &'static str)>) {
    let rest = rest.trim();
    let mut ty = None;
    let mut header = rest;
    if let Some(first) = rest.split_whitespace().next() {
        if let Some(found) = DeclTy::from_name(first) {
            ty = Some(found.label());
            header = rest[first.len()..].trim_start();
        }
    }
    // C-style headers start with `(i = 1; ...`.
    let name = header
        .trim_start_matches('(')
        .split('=')
        .next()
        .unwrap_or("")
        .trim();
    put_type(map, name, Some(ty.unwrap_or("Integer")));
}

fn record_assignment(text: &str, map: &mut Vec<(String, &'static str)>) {
    let Some(eq) = text.find('=') else {
        return;
    };
    if text[eq..].starts_with("==") {
        return;
    }
    let name = text[..eq].trim();
    if name.split_whitespace().count() != 1 {
        return;
    }
    put_type(map, name, infer_type(&text[eq + 1..]));
}

/// A light symbol table for hints and completion, inferred from the source text.
pub(crate) fn source_types(source: &str) -> Vec<(String, &'static str)> {
    let mut map = Vec::new();
    for raw in source.lines() {
        let text = prog::strip_comment(raw).trim();
        if text.is_empty() {
            continue;
        }
        let first = text.split_whitespace().next().unwrap_or("");
        let lower = first.to_ascii_lowercase();
        match lower.as_str() {
            "declare" | "set" => record_declaration(&text[first.len()..], &mut map),
            "for" => record_for(&text[first.len()..], &mut map),
            "start" | "end" | "if" | "else" | "elseif" | "endif" | "while" | "endwhile"
            | "next" | "endfor" | "display" | "output" | "print" | "prompt" | "input" | "read"
            | "calculate" => {}
            word => {
                if DeclTy::from_name(word).is_some() {
                    record_declaration(text, &mut map);
                } else {
                    record_assignment(text, &mut map);
                }
            }
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_pairs_parens_and_quotes() {
        // Open paren adds the closing one and keeps the caret inside.
        let (out, at) = auto_close_pair("Display ", "Display (", 9).unwrap();
        assert_eq!(out, "Display ()");
        assert_eq!(at, 9);
        // Paren with a closing one already there is left alone.
        assert!(auto_close_pair("Display ", "Display ()", 9).is_none());
        // Typing the closing paren steps over the existing one.
        let (out, at) = auto_close_pair("Display ()", "Display ())", 10).unwrap();
        assert_eq!(out, "Display ()");
        assert_eq!(at, 10);
        // Opening quote adds its partner.
        let (out, at) = auto_close_pair("Display ", "Display \"", 9).unwrap();
        assert_eq!(out, "Display \"\"");
        assert_eq!(at, 9);
        // A quote that closes an open string does not get a partner.
        assert!(auto_close_pair("Display \"hi", "Display \"hi\"", 12).is_none());
        // A quote typed just before an existing quote steps over it.
        let (out, at) = auto_close_pair("Display \"hi\"", "Display \"hi\"\"", 12).unwrap();
        assert_eq!(out, "Display \"hi\"\"");
        assert_eq!(at, 13);
        // Normal letters are not touched.
        assert!(auto_close_pair("Displa", "Display", 7).is_none());
    }

    #[test]
    fn auto_closes_blocks_with_indented_body() {
        let source = "IF price > 10\n";
        let (out, cursor) = auto_format(source, source.chars().count()).unwrap();
        assert_eq!(out, "IF price > 10\n\t\nEndIf");
        assert_eq!(cursor, "IF price > 10\n\t".chars().count());

        let source = "    While x > 0\n";
        let (out, _) = auto_format(source, source.chars().count()).unwrap();
        assert_eq!(out, "    While x > 0\n        \n    EndWhile");

        let source = "For Integer i = 1 to 5\n";
        let (out, _) = auto_format(source, source.chars().count()).unwrap();
        assert_eq!(out, "For Integer i = 1 to 5\n\t\nEndFor");
    }

    #[test]
    fn auto_format_keeps_existing_terminator() {
        let source = "If x > 0\n    \nEndIf\n";
        let (out, _) = auto_format(source, "If x > 0\n".chars().count()).unwrap();
        assert_eq!(out.matches("EndIf").count(), 1);
    }

    #[test]
    fn auto_format_dedents_after_terminators() {
        let source = "        EndIf\n";
        let (out, _) = auto_format(source, source.chars().count()).unwrap();
        assert_eq!(out, "        EndIf\n    ");

        let source = "\t\tEndIf\n";
        let (out, _) = auto_format(source, source.chars().count()).unwrap();
        assert_eq!(out, "\t\tEndIf\n\t");
    }

    #[test]
    fn examples_indent_with_tabs() {
        for (name, code) in crate::app::EXAMPLES {
            for line in code.lines() {
                assert!(
                    !line.starts_with(' '),
                    "{name} indents with spaces: {line:?}"
                );
            }
        }
    }

    #[test]
    fn prefix_is_the_word_under_the_cursor() {
        let source = "Displa";
        let (start, end, prefix, in_string) = prefix_at(source, 4).unwrap();
        assert_eq!(
            (start, end, prefix.as_str(), in_string),
            (0, 6, "Disp", false)
        );

        assert!(prefix_at("Display 1 // comm", 17).is_none());
    }

    #[test]
    fn prefix_inside_a_string_completes_string_literals() {
        let (start, end, prefix, in_string) = prefix_at("Display 'Hello'", 12).unwrap();
        assert_eq!(
            (start, end, prefix.as_str(), in_string),
            (9, 12, "Hel", true)
        );

        let offers = string_offers(
            "",
            "IF code == 'WH'\nDisplay 'White Hoodie'\nDisplay 'Show'\n",
        );
        assert_eq!(offers.len(), 3);
        assert_eq!(offers[0].text, "WH");

        let offers = string_offers("wh", "IF code == 'WH'\nDisplay 'White Hoodie'\n");
        assert_eq!(offers.len(), 2);
        assert_eq!(offers[1].text, "White Hoodie");
    }

    #[test]
    fn types_are_inferred_from_course_style_source() {
        let types = source_types(
            "Declare price, name, code\nprice = 79.00\nname = 'Ada'\nRead code\nFor Integer i = 1 to 5\n",
        );
        assert!(types.iter().any(|(n, t)| n == "price" && *t == "Number"));
        assert!(types.iter().any(|(n, t)| n == "name" && *t == "String"));
        assert!(types.iter().any(|(n, t)| n == "i" && *t == "Integer"));
        assert!(types.iter().any(|(n, t)| n == "code" && t.is_empty()));
    }
}
