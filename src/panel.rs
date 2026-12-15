use crate::app::{App, PanelTab};
use crate::chrome::{self, Icon};
use crate::interp::Status;
use crate::theme::{self, Accent, Mode, Theme};
use egui::{
    Frame, Label, Margin, RichText, Rounding, ScrollArea, Sense, Stroke, Vec2,
};

/// Space between a section label and its content.
const LABEL_GAP: f32 = 10.0;
/// Space above and below a hairline between two sections.
const SECTION_GAP: f32 = 16.0;

impl App {
    pub fn panel_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        ui.add_space(14.0);
        let labels: Vec<&str> = PanelTab::ALL.iter().map(|tab| tab.label()).collect();
        let selected = PanelTab::ALL
            .iter()
            .position(|tab| *tab == self.panel_tab)
            .unwrap_or(0);
        let width = ui.available_width();
        if let Some(index) = chrome::segmented(ui, theme, width, 32.0, &labels, selected) {
            self.panel_tab = PanelTab::ALL[index];
        }
        ui.add_space(16.0);
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                match self.panel_tab {
                    PanelTab::Variables => self.variables_tab(ui, theme),
                    PanelTab::Reference => self.reference_tab(ui, theme),
                    PanelTab::Settings => self.settings_tab(ui, theme),
                }
                ui.add_space(20.0);
            });
    }

    fn variables_tab(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        if let Some(problem) = &self.problem {
            problem_card(
                ui,
                theme,
                format!("Line {}", problem.line),
                &problem.message,
                problem.hint(),
            );
            divider(ui, theme);
        } else if let Some(machine) = &self.machine
            && machine.status == Status::Error
        {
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
            problem_card(
                ui,
                theme,
                format!("Run stopped on line {line}"),
                detail,
                crate::prog::hint_for(detail),
            );
            divider(ui, theme);
        }

        let Some(machine) = &self.machine else {
            ui.label(
                RichText::new("No variables yet")
                    .font(theme::semibold(12.5))
                    .color(theme.text),
            );
            ui.add_space(5.0);
            ui.label(
                RichText::new("Run (F5) or step (F10) through the program and every value it creates appears here.")
                    .font(theme::sans(11.5))
                    .color(theme.muted),
            );
            return;
        };

        let rows = machine.variable_rows();
        if rows.is_empty() {
            ui.label(
                RichText::new("This program keeps no values between steps.")
                    .font(theme::sans(11.5))
                    .color(theme.muted),
            );
        } else {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (name, ty, value) in rows {
                chrome::row(
                    ui,
                    20.0,
                    |ui| {
                        ui.label(
                            RichText::new(&name)
                                .font(theme::mono(11.5))
                                .color(theme.text),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(ty.to_uppercase())
                                .font(theme::semibold(8.5))
                                .color(theme.faint),
                        );
                    },
                    |ui| {
                        ui.add(
                            Label::new(
                                RichText::new(shorten(&value, 20))
                                    .font(theme::mono(11.0))
                                    .color(theme.muted),
                            )
                            .truncate(),
                        );
                    },
                );
                ui.add_space(5.0);
            }
        }
        if machine.waiting.is_some() {
            ui.add_space(10.0);
            let waiting = |ui: &mut egui::Ui| {
                ui.horizontal(|ui| {
                    chrome::status_dot(ui, theme.warn);
                    ui.add_space(5.0);
                    ui.label(
                        RichText::new("Waiting for input in the console.")
                            .font(theme::sans(10.5))
                            .color(theme.warn),
                    );
                });
            };
            waiting(ui);
        }
    }

    fn reference_tab(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (label, rows) in [
            (
                "Program",
                &[
                    ("START", "block"),
                    ("END", "block"),
                    ("DISPLAY \"Total: \", total", "output"),
                    ("PROMPT \"Quantity? \"", "input"),
                    ("READ quantity", "input"),
                    ("DISPLAY \"Done\", newline", "output"),
                    ("// note", "comment"),
                ][..],
            ),
            (
                "Values",
                &[
                    ("DECLARE count, total", "declare"),
                    ("SET count = 0", "assign"),
                    ("total = price * quantity", "assign"),
                    ("\"Hello, \" + name", "join text"),
                    ("IF (total >= 100) AND ok", "test"),
                    ("ELSE IF, ELSE, ENDIF", "branch"),
                ][..],
            ),
            (
                "Loops",
                &[
                    ("WHILE x > 0", "loop"),
                    ("ENDWHILE", "end loop"),
                    ("FOR i = 1 TO 10, Step 1", "counted"),
                    ("FOR (i = 1; i <= 10; i++)", "counted"),
                    ("ENDFOR", "end loop"),
                ][..],
            ),
            (
                "Functions",
                &[
                    ("abs  floor  ceil  round", "maths"),
                    ("sqrt  min  max  len", "maths"),
                ][..],
            ),
        ] {
            section_label(ui, theme, label);
            ui.add_space(8.0);
            for (snippet, kind) in rows {
                reference_row(ui, theme, snippet, kind);
            }
            ui.add_space(16.0);
        }

        divider(ui, theme);
        ui.label(
            RichText::new("Enter after START, IF, FOR or WHILE adds the closing line for you.")
                .font(theme::sans(11.5))
                .color(theme.muted),
        );
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        section_label(ui, theme, "Appearance");
        ui.add_space(LABEL_GAP);
        let labels: Vec<&str> = Mode::ALL.iter().map(|mode| mode.label()).collect();
        let selected = Mode::ALL
            .iter()
            .position(|mode| *mode == self.settings.mode)
            .unwrap_or(0);
        let width = ui.available_width();
        if let Some(index) = chrome::segmented(ui, theme, width, 32.0, &labels, selected) {
            self.settings.mode = Mode::ALL[index];
        }

        ui.add_space(12.0);
        let accent_name = self.settings.accent.label();
        chrome::row(
            ui,
            28.0,
            |ui| {
                for accent in Accent::ALL {
                    let selected = self.settings.accent == accent;
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(32.0, 28.0), Sense::click());
                    let center = rect.center();
                    let color = accent.color(self.settings.mode);
                    ui.painter().circle_filled(center, 7.5, color);
                    if selected {
                        ui.painter()
                            .circle_stroke(center, 10.5, Stroke::new(1.0_f32, theme.text));
                    } else if response.hovered() {
                        ui.painter()
                            .circle_stroke(center, 11.0, Stroke::new(1.0_f32, theme.hairline));
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if response.clicked() {
                        self.settings.accent = accent;
                    }
                    response.on_hover_text(accent.label());
                    ui.add_space(2.0);
                }
            },
            |ui| {
                ui.label(
                    RichText::new(accent_name)
                        .font(theme::sans(10.5))
                        .color(theme.muted),
                );
            },
        );

        divider(ui, theme);
        section_label(ui, theme, "Editor");
        ui.add_space(LABEL_GAP);
        chrome::row(
            ui,
            30.0,
            |ui| {
                ui.label(
                    RichText::new("Line numbers")
                        .font(theme::sans(12.0))
                        .color(theme.text),
                );
            },
            |ui| {
                chrome::toggle(ui, theme, &mut self.settings.show_line_numbers);
            },
        );
        ui.add_space(6.0);
        chrome::row(
            ui,
            30.0,
            |ui| {
                ui.label(
                    RichText::new("Font size")
                        .font(theme::sans(12.0))
                        .color(theme.text),
                );
            },
            |ui| {
                chrome::stepper(ui, theme, &mut self.settings.editor_font, 12.0..=18.0, 0.5);
            },
        );
        ui.add_space(6.0);
        let font_name = self
            .custom_font_name
            .clone()
            .unwrap_or_else(|| "IBM Plex Mono".to_string());
        chrome::row(
            ui,
            30.0,
            |ui| {
                ui.label(
                    RichText::new("Code font")
                        .font(theme::sans(12.0))
                        .color(theme.text),
                );
            },
            |ui| {
                if chrome::soft_button(ui, theme, "Import", Vec2::new(62.0, 26.0), true)
                    .on_hover_text("Load a .ttf or .otf for the editor")
                    .clicked()
                {
                    self.import_editor_font(ui.ctx());
                }
                if self.custom_font_name.is_some()
                    && chrome::soft_button(ui, theme, "Reset", Vec2::new(58.0, 26.0), true)
                        .on_hover_text("Back to IBM Plex Mono")
                        .clicked()
                {
                    crate::theme::install_fonts(ui.ctx());
                    self.custom_font_name = None;
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new(font_name)
                        .font(theme::sans(10.5))
                        .color(theme.faint),
                );
            },
        );

        divider(ui, theme);
        section_label(ui, theme, "Shortcuts");
        ui.add_space(LABEL_GAP);
        for (keys, action) in [
            ("F5", "Run"),
            ("F10", "Step one line"),
            ("Tab", "Indent, or next hint"),
            ("Ctrl+Space", "Autocomplete"),
            ("Ctrl+S", "Save"),
            ("Ctrl+O", "Open"),
        ] {
            chrome::row(
                ui,
                22.0,
                |ui| {
                    ui.label(
                        RichText::new(keys)
                            .font(theme::mono(10.5))
                            .color(theme.text),
                    );
                },
                |ui| {
                    ui.label(
                        RichText::new(action)
                            .font(theme::sans(11.0))
                            .color(theme.muted),
                    );
                },
            );
            ui.add_space(4.0);
        }
    }
}

fn problem_card(ui: &mut egui::Ui, theme: &Theme, title: String, message: &str, hint: Option<&str>) {
    Frame::none()
        .fill(theme.error_soft)
        .stroke(Stroke::new(1.0_f32, theme::alpha(theme.error, 80)))
        .rounding(Rounding::same(theme::RADIUS_PANE))
        .inner_margin(Margin::symmetric(13.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                chrome::paint(ui.painter(), rect, Icon::Problem, theme.error);
                ui.add_space(3.0);
                ui.label(
                    RichText::new(title)
                        .font(theme::semibold(11.5))
                        .color(theme.error),
                );
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(message)
                    .font(theme::sans(11.8))
                    .color(theme.text),
            );
            if let Some(hint) = hint {
                ui.add_space(7.0);
                ui.label(
                    RichText::new(hint)
                        .font(theme::sans(11.0))
                        .color(theme.muted),
                );
            }
        });
}

fn reference_row(ui: &mut egui::Ui, theme: &Theme, snippet: &str, kind: &str) {
    chrome::row(
        ui,
        20.0,
        |ui| {
            ui.label(
                RichText::new(snippet)
                    .font(theme::mono(10.5))
                    .color(theme.text),
            );
        },
        |ui| {
            ui.label(
                RichText::new(kind)
                    .font(theme::sans(9.5))
                    .color(theme.faint),
            );
        },
    );
    ui.add_space(6.0);
}

fn section_label(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    chrome::overline(ui, theme, text);
}

fn divider(ui: &mut egui::Ui, theme: &Theme) {
    ui.add_space(SECTION_GAP);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, theme.hairline),
    );
    ui.add_space(SECTION_GAP);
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
