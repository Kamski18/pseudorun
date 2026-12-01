use crate::app::App;
use crate::interp::Status;
use crate::theme::{self, Accent, Mode, Theme};
use egui::{
    Align, Button, Frame, Label, Layout, Margin, RichText, Rounding, ScrollArea, Sense, Stroke,
    Vec2,
};

/// Vertical rhythm shared by every inspector section.
const LABEL_GAP: f32 = 10.0;
/// Space above and below a hairline between two sections.
const SECTION_GAP: f32 = 18.0;
/// Gap between the rows inside a list (variables, shortcuts, ...).
const ROW_GAP: f32 = 6.0;

impl App {
    pub fn panel_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        ui.label(
            RichText::new("INSPECTOR")
                .font(theme::semibold(9.5))
                .color(theme.faint),
        );
        ui.add_space(14.0);
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Leave room for the floating scroll bar so text never runs under it.
                ui.set_width((ui.available_width() - 10.0).max(80.0));

                let mut state_rendered = self.problem_section(ui, theme);
                state_rendered |= self.variables_section(ui, theme);
                if state_rendered {
                    section_break(ui, theme);
                }

                self.reference_section(ui, theme);
                section_break(ui, theme);
                self.appearance_section(ui, theme);
                section_break(ui, theme);
                self.shortcuts_section(ui, theme);
                ui.add_space(24.0);
            });
    }

    fn problem_section(&mut self, ui: &mut egui::Ui, theme: &Theme) -> bool {
        if let Some(problem) = &self.problem {
            micro(ui, "PROBLEM", theme.error);
            ui.add_space(LABEL_GAP);
            ui.label(
                RichText::new(format!("Line {}", problem.line))
                    .font(theme::semibold(10.0))
                    .color(theme.error),
            );
            ui.add_space(5.0);
            ui.label(
                RichText::new(&problem.message)
                    .font(theme::sans(11.8))
                    .color(theme.text),
            );
            if let Some(hint) = problem.hint() {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(hint)
                        .font(theme::sans(11.0))
                        .color(theme.muted),
                );
            }
            return true;
        }
        if let Some(machine) = &self.machine {
            if machine.status == Status::Error {
                let line = machine.error_line.unwrap_or(0);
                let message = machine
                    .console
                    .iter()
                    .rev()
                    .find(|l| l.kind == crate::interp::LineKind::Error)
                    .map(|l| l.text.clone())
                    .unwrap_or_else(|| "Execution stopped.".to_string());
                let prefix = format!("Line {line}: ");
                let detail = message.strip_prefix(&prefix).unwrap_or(&message);
                micro(ui, "RUN STOPPED", theme.error);
                ui.add_space(LABEL_GAP);
                ui.label(
                    RichText::new(format!("Line {line}"))
                        .font(theme::semibold(10.0))
                        .color(theme.error),
                );
                ui.add_space(5.0);
                ui.label(
                    RichText::new(detail)
                        .font(theme::sans(11.8))
                        .color(theme.text),
                );
                if let Some(hint) = crate::prog::hint_for(detail) {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(hint)
                            .font(theme::sans(11.0))
                            .color(theme.muted),
                    );
                }
                return true;
            }
        }
        false
    }

    fn variables_section(&mut self, ui: &mut egui::Ui, theme: &Theme) -> bool {
        let Some(machine) = &self.machine else {
            return false;
        };
        micro(ui, "VARIABLES", theme.faint);
        ui.add_space(LABEL_GAP);
        let rows = machine.variable_rows();
        if rows.is_empty() {
            ui.label(
                RichText::new("No variables yet.")
                    .font(theme::sans(11.5))
                    .color(theme.faint),
            );
        } else {
            ScrollArea::vertical()
                .max_height(170.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for (name, ty, value) in rows {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&name)
                                    .font(theme::mono(11.5))
                                    .color(theme.text),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(ty.to_uppercase())
                                    .font(theme::sans(8.2))
                                    .color(theme.faint),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(shorten(&value, 22))
                                            .font(theme::mono(11.0))
                                            .color(theme.muted),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                        ui.add_space(ROW_GAP);
                    }
                });
        }
        if machine.waiting.is_some() {
            ui.add_space(10.0);
            ui.label(
                RichText::new("Waiting for input in the console.")
                    .font(theme::sans(10.5))
                    .color(theme.warn),
            );
        }
        true
    }

    fn reference_section(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        micro(ui, "QUICK REFERENCE", theme.faint);
        ui.add_space(LABEL_GAP);
        Frame::none()
            .fill(theme.raised)
            .rounding(Rounding::same(7.0))
            .inner_margin(Margin::symmetric(12.0, 10.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 4.0;
                for snippet in [
                    "Start ... End",
                    "Declare name, total",
                    "Set total = 0",
                    "String name = \"Ada\"",
                    "Display \"Hi\", name",
                    "Prompt \"Your name?\"",
                    "Read name",
                    "If x > 5 ... EndIf",
                    "While x > 0 ... EndWhile",
                    "For Integer i = 1 to 10",
                    "  ...",
                    "EndFor",
                    "value = abs(-3) + min(2, 4)",
                ] {
                    ui.label(
                        RichText::new(snippet)
                            .font(theme::mono(10.5))
                            .color(theme.muted),
                    );
                }
            });
        ui.add_space(12.0);
        for paragraph in [
            "Else and ElseIf go between If and EndIf. Use & to join text, / to divide.",
            "Press Enter after Start, If, For or While and the closing line is added for you.",
        ] {
            ui.label(
                RichText::new(paragraph)
                    .font(theme::sans(11.5))
                    .color(theme.faint),
            );
            ui.add_space(8.0);
        }
    }

    fn appearance_section(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        micro(ui, "APPEARANCE", theme.faint);
        ui.add_space(LABEL_GAP);
        let gap = 8.0;
        let width = (ui.available_width() - gap) * 0.5;
        ui.horizontal(|ui| {
            for mode in Mode::ALL {
                let selected = self.settings.mode == mode;
                let resp = ui.add(
                    Button::new(RichText::new(mode.label()).font(theme::sans(11.5)).color(
                        if selected {
                            theme.accent_text
                        } else {
                            theme.muted
                        },
                    ))
                    .fill(if selected { theme.accent } else { theme.raised })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if selected {
                            theme.accent
                        } else {
                            theme.hairline
                        },
                    ))
                    .rounding(Rounding::same(6.0))
                    .min_size(Vec2::new(width, 28.0)),
                );
                if resp.clicked() {
                    self.settings.mode = mode;
                }
            }
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            for accent in Accent::ALL {
                let selected = self.settings.accent == accent;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(30.0, 28.0), Sense::click());
                let center = rect.center();
                let color = accent.color(self.settings.mode);
                ui.painter().circle_filled(center, 7.0, color);
                if selected {
                    ui.painter()
                        .circle_stroke(center, 10.0, Stroke::new(1.5_f32, theme.text));
                } else if resp.hovered() {
                    ui.painter()
                        .circle_stroke(center, 10.0, Stroke::new(1.0_f32, theme.faint));
                }
                if resp.clicked() {
                    self.settings.accent = accent;
                }
                resp.on_hover_text(accent.label());
            }
        });

        ui.add_space(24.0);
        micro(ui, "EDITOR", theme.faint);
        ui.add_space(LABEL_GAP);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Code font")
                    .font(theme::sans(11.0))
                    .color(theme.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.custom_font_name.is_some()
                    && ui
                        .add(
                            Button::new(
                                RichText::new("Default")
                                    .font(theme::sans(10.5))
                                    .color(theme.muted),
                            )
                            .frame(false),
                        )
                        .on_hover_text("Back to IBM Plex Mono")
                        .clicked()
                {
                    crate::theme::install_fonts(ui.ctx());
                    self.custom_font_name = None;
                }
                if ui
                    .add(
                        Button::new(
                            RichText::new("Import…")
                                .font(theme::sans(10.5))
                                .color(theme.text),
                        )
                        .fill(theme.raised)
                        .stroke(Stroke::new(1.0_f32, theme.hairline))
                        .rounding(Rounding::same(5.0)),
                    )
                    .on_hover_text("Load a .ttf or .otf for the editor")
                    .clicked()
                {
                    self.import_editor_font(ui.ctx());
                }
            });
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                self.custom_font_name
                    .clone()
                    .unwrap_or_else(|| "IBM Plex Mono".to_string()),
            )
            .font(theme::sans(10.5))
            .color(theme.faint),
        );
        ui.add_space(10.0);
        ui.checkbox(
            &mut self.settings.show_line_numbers,
            RichText::new("Line numbers").font(theme::sans(11.5)),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Font size")
                    .font(theme::sans(11.0))
                    .color(theme.muted),
            );
            ui.add(
                egui::Slider::new(&mut self.settings.editor_font, 12.0..=18.0)
                    .step_by(0.5)
                    .show_value(false)
                    .trailing_fill(true),
            );
            ui.label(
                RichText::new(format!("{:.1}", self.settings.editor_font))
                    .font(theme::mono(10.0))
                    .color(theme.faint),
            );
        });
    }

    fn shortcuts_section(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        micro(ui, "SHORTCUTS", theme.faint);
        ui.add_space(LABEL_GAP);
        for (keys, action) in [
            ("F5", "Run"),
            ("F10", "Step one line"),
            ("Tab", "Indent (Shift+Tab dedents)"),
            ("Ctrl+Space", "Autocomplete"),
            ("Tab", "Next autocomplete pick"),
            ("Ctrl+S", "Save"),
            ("Ctrl+Z", "Undo in editor"),
            ("Ctrl+O", "Open"),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(keys)
                        .font(theme::mono(10.0))
                        .color(theme.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(action)
                            .font(theme::sans(10.5))
                            .color(theme.faint),
                    );
                });
            });
            ui.add_space(ROW_GAP);
        }
    }
}

fn section_break(ui: &mut egui::Ui, theme: &Theme) {
    ui.add_space(SECTION_GAP);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, theme.hairline),
    );
    ui.add_space(SECTION_GAP);
}

fn micro(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    ui.label(
        RichText::new(text)
            .font(crate::theme::semibold(9.0))
            .color(color),
    );
}

fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
