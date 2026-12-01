use crate::app::App;
use crate::interp::{LineKind, Status};
use crate::theme::{self, Theme};
use egui::{
    Align, Button, Frame, Key, Label, Layout, Margin, RichText, Rounding, ScrollArea, Sense,
    Stroke, TextEdit, Vec2,
};

impl App {
    pub fn console_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        if self.console_open {
            self.console_resize(ui);
        }
        ui.set_min_height(ui.available_height());
        let waiting = self
            .machine
            .as_ref()
            .map(|m| m.status == Status::WaitingInput)
            .unwrap_or(false);

        let (status, status_color) = match &self.machine {
            None => ("IDLE", theme.faint),
            Some(m) => match m.status {
                Status::Running if self.continuous => ("RUNNING", theme.ok),
                Status::Running if m.steps == 0 => ("READY", theme.warn),
                Status::Running => ("PAUSED", theme.warn),
                Status::WaitingInput => ("INPUT NEEDED", theme.warn),
                Status::Finished => ("FINISHED", theme.ok),
                Status::Error => ("ERROR", theme.error),
            },
        };
        let steps = self.machine.as_ref().map(|m| m.steps).unwrap_or(0);
        let line_count = self.machine.as_ref().map(|m| m.console.len()).unwrap_or(0);

        ui.add_space(7.0);
        ui.horizontal(|ui| {
            ui.add_space(14.0);
            let (dot, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 3.0, status_color);
            ui.label(
                RichText::new("CONSOLE")
                    .font(theme::semibold(9.5))
                    .color(theme.faint),
            );
            ui.label(
                RichText::new(status)
                    .font(theme::semibold(9.5))
                    .color(status_color),
            );
            if self.machine.is_some() {
                let unit = if steps == 1 { "step" } else { "steps" };
                ui.label(
                    RichText::new(format!("· {steps} {unit}"))
                        .font(theme::mono(9.5))
                        .color(theme.faint),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(10.0);
                let clear = ui.add_enabled(
                    line_count > 0,
                    Button::new(
                        RichText::new("Clear")
                            .font(theme::sans(10.5))
                            .color(theme.muted),
                    )
                    .frame(false)
                    .rounding(Rounding::same(4.0)),
                );
                if clear.on_hover_text("Clear console output").clicked() {
                    if let Some(m) = &mut self.machine {
                        m.console.clear();
                    }
                }
                let toggle = if self.console_open {
                    "Shrink"
                } else {
                    "Expand"
                };
                let hint = if self.console_open {
                    "Shrink the console back to just its header"
                } else {
                    "Expand the console again"
                };
                if ui
                    .add(
                        Button::new(
                            RichText::new(toggle)
                                .font(theme::sans(10.5))
                                .color(theme.muted),
                        )
                        .frame(false)
                        .rounding(Rounding::same(4.0)),
                    )
                    .on_hover_text(hint)
                    .clicked()
                {
                    self.console_open = !self.console_open;
                }
            });
        });

        let separator_y = ui.max_rect().top() + 33.0;
        ui.painter().hline(
            ui.max_rect().x_range(),
            separator_y,
            Stroke::new(1.0_f32, theme.hairline),
        );
        ui.add_space(6.0);

        if !self.console_open {
            if waiting {
                self.input_row(ui, theme);
            }
            return;
        }

        let input_h = if waiting { 38.0 } else { 0.0 };
        let body_height = (ui.available_height() - input_h - 8.0).max(30.0);
        Frame::none()
            .inner_margin(Margin {
                left: 14.0,
                right: 14.0,
                top: 3.0,
                bottom: 2.0,
            })
            .show(ui, |ui| {
                let empty = self
                    .machine
                    .as_ref()
                    .map(|m| m.console.is_empty())
                    .unwrap_or(true);
                if empty {
                    let hint = if self.machine.is_some() {
                        "No output yet."
                    } else {
                        "Run the program to see output here."
                    };
                    ui.label(
                        RichText::new(hint)
                            .font(theme::sans(11.5))
                            .color(theme.faint),
                    );
                    return;
                }
                let lines = &self
                    .machine
                    .as_ref()
                    .map(|m| m.console.as_slice())
                    .unwrap_or(&[]);
                ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .max_height(body_height)
                    .auto_shrink([false, false])
                    .show_rows(ui, 18.0, lines.len(), |ui, range| {
                        for i in range {
                            let line = &lines[i];
                            let color = match line.kind {
                                LineKind::Output => theme.text,
                                LineKind::Error => theme.error,
                            };
                            ui.add(
                                Label::new(
                                    RichText::new(line.text.clone())
                                        .font(theme::mono(12.0))
                                        .color(color),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&line.text);
                        }
                    });
            });

        if waiting {
            self.input_row(ui, theme);
        }
    }

    fn input_row(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let Some(machine) = &self.machine else {
            return;
        };
        let prompt = match &machine.waiting {
            Some(waiting) => match &waiting.prompt {
                Some(prompt) => prompt.clone(),
                None => waiting.name.clone(),
            },
            None => return,
        };

        Frame::none()
            .fill(theme.raised)
            .inner_margin(Margin {
                left: 14.0,
                right: 14.0,
                top: 4.0,
                bottom: 6.0,
            })
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("›")
                            .font(theme::semibold(14.0))
                            .color(theme.accent),
                    );
                    ui.label(
                        RichText::new(&prompt)
                            .font(theme::mono(11.5))
                            .color(theme.text),
                    );
                    let response = ui.add(
                        TextEdit::singleline(&mut self.input_text)
                            .id(egui::Id::new("console_input"))
                            .font(theme::mono(12.0))
                            .hint_text("type a value and press Enter")
                            .desired_width((ui.available_width() - 52.0).max(80.0))
                            .margin(Vec2::new(7.0, 4.0)),
                    );
                    if self.focus_input {
                        response.request_focus();
                        self.focus_input = false;
                    }
                    // A single-line TextEdit gives up focus when Enter is pressed, so the
                    // key arrives together with `lost_focus` rather than `has_focus`.
                    if (response.lost_focus() || response.has_focus())
                        && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        self.submit_console_input();
                    }
                    ui.label(
                        RichText::new("Enter")
                            .font(theme::sans(9.5))
                            .color(theme.faint),
                    );
                });
            });
    }

    /// Drag the top edge of the console to change its height.
    fn console_resize(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let handle = egui::Rect::from_min_size(rect.left_top(), egui::Vec2::new(rect.width(), 5.0));
        let response = ui.interact(handle, ui.id().with("console_resize"), Sense::drag());
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        if response.dragged() {
            let max = (ui.ctx().screen_rect().height() * 0.6).max(200.0);
            self.console_height = (self.console_height - response.drag_delta().y).clamp(120.0, max);
        }
    }

    fn submit_console_input(&mut self) {
        let value = self.input_text.clone();
        let result = match &mut self.machine {
            Some(machine) => machine.submit_input(&value),
            None => return,
        };
        match result {
            Ok(()) => {
                self.input_text.clear();
                self.focus_input = false;
                if self.resume_after_input {
                    self.continuous = true;
                    self.resume_after_input = false;
                }
            }
            Err(e) => self.toast(e, true),
        }
    }
}
