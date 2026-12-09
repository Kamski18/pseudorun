use crate::app::App;
use crate::chrome::{self, Icon};
use crate::interp::{LineKind, Status};
use crate::theme::{self, Theme, RADIUS_CONTROL};
use egui::{
    Align, Frame, Key, Layout, Margin, RichText, Rounding, ScrollArea, Sense, Stroke, TextEdit, Vec2,
};

impl App {
    pub fn console_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        if self.console_open {
            self.console_resize(ui);
        }
        let waiting = self
            .machine
            .as_ref()
            .map(|m| m.status == Status::WaitingInput)
            .unwrap_or(false);
        let (status, status_color) = self.status_label(theme);
        let steps = self.machine.as_ref().map(|m| m.steps).unwrap_or(0);
        let line_count = self.machine.as_ref().map(|m| m.console.len()).unwrap_or(0);

        let header = ui
            .allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 36.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_space(theme::EDGE);
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    chrome::paint(ui.painter(), rect, Icon::Terminal, theme.muted);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Console")
                            .font(theme::semibold(11.5))
                            .color(theme.text),
                    );
                    ui.add_space(10.0);
                    chrome::status_dot(ui, status_color);
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(status)
                            .font(theme::sans(10.5))
                            .color(status_color),
                    );
                    if self.machine.is_some() {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("{steps} steps"))
                                .font(theme::mono(10.0))
                                .color(theme.faint),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(theme::EDGE - 6.0);
                        let toggle = if self.console_open {
                            Icon::ChevronDown
                        } else {
                            Icon::ChevronUp
                        };
                        let hint = if self.console_open {
                            "Collapse the console to its header"
                        } else {
                            "Expand the console"
                        };
                        if chrome::icon_button(ui, theme, toggle, hint, true).clicked() {
                            self.console_open = !self.console_open;
                        }
                        if chrome::icon_button(
                            ui,
                            theme,
                            Icon::Trash,
                            "Clear the console output",
                            line_count > 0,
                        )
                        .clicked()
                        {
                            if let Some(m) = &mut self.machine {
                                m.console.clear();
                            }
                        }
                    });
                },
            )
            .response
            .rect;
        ui.painter().hline(
            ui.max_rect().x_range(),
            header.bottom() - 0.5,
            Stroke::new(1.0_f32, theme.hairline),
        );

        if !self.console_open {
            if waiting {
                ui.add_space(6.0);
                self.input_row(ui, theme);
            }
            return;
        }

        let input_h = if waiting { 48.0 } else { 0.0 };
        let body_height = (ui.available_height() - input_h - 12.0).max(30.0);
        Frame::none()
            .inner_margin(Margin {
                left: theme::EDGE,
                right: theme::EDGE,
                top: 8.0,
                bottom: 2.0,
            })
            .show(ui, |ui| {
                let empty = self
                    .machine
                    .as_ref()
                    .map(|m| m.console.is_empty())
                    .unwrap_or(true);
                if empty {
                    // The one quiet, composed moment: before the first run.
                    let height = ui.available_height().max(40.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width(), height),
                        Layout::top_down(Align::Center),
                        |ui| {
                            ui.add_space((height * 0.5 - 36.0).max(2.0));
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                            chrome::paint(
                                ui.painter(),
                                rect,
                                Icon::Terminal,
                                theme::alpha(theme.faint, 200),
                            );
                            ui.add_space(7.0);
                            ui.label(
                                RichText::new("Output appears here as the program runs.")
                                    .font(theme::sans(11.5))
                                    .color(theme.muted),
                            );
                            ui.add_space(9.0);
                            ui.allocate_ui_with_layout(
                                Vec2::new(180.0, 20.0),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    chrome::keycap(ui, theme, "F5");
                                    ui.add_space(5.0);
                                    ui.label(
                                        RichText::new("Run")
                                            .font(theme::sans(10.5))
                                            .color(theme.faint),
                                    );
                                    ui.add_space(14.0);
                                    chrome::keycap(ui, theme, "F10");
                                    ui.add_space(5.0);
                                    ui.label(
                                        RichText::new("Step")
                                            .font(theme::sans(10.5))
                                            .color(theme.faint),
                                    );
                                },
                            );
                        },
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
                    .show_rows(ui, 19.0, lines.len(), |ui, range| {
                        for i in range {
                            let line = &lines[i];
                            let color = match line.kind {
                                LineKind::Output => theme.text,
                                LineKind::Error => theme.error,
                            };
                            ui.add(
                                egui::Label::new(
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
            ui.add_space(4.0);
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
            .inner_margin(Margin {
                left: theme::EDGE,
                right: theme::EDGE,
                top: 0.0,
                bottom: 8.0,
            })
            .show(ui, |ui| {
                Frame::none()
                    .fill(theme.panel)
                    .stroke(Stroke::new(1.0_f32, theme.hairline))
                    .rounding(Rounding::same(RADIUS_CONTROL))
                    .inner_margin(Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("›")
                                    .font(theme::semibold(13.0))
                                    .color(theme.accent),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(&prompt)
                                    .font(theme::mono(11.5))
                                    .color(theme.muted),
                            );
                            ui.add_space(8.0);
                            let response = ui.add(
                                TextEdit::singleline(&mut self.input_text)
                                    .id(egui::Id::new("console_input"))
                                    .font(theme::mono(12.0))
                                    .hint_text("type a value")
                                    .desired_width((ui.available_width() - 50.0).max(80.0))
                                    .frame(false)
                                    .margin(Vec2::new(0.0, 3.0)),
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
                            chrome::keycap(ui, theme, "Enter");
                        });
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
            // A drag tracks the pointer 1:1, with no easing lag behind it.
            self.console_shown = self.console_height;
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
