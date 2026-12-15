use crate::chrome::{self, Icon};
use crate::editor::{Completion, SmoothCaret};
use crate::interp::{Machine, Snapshot, Status};
use crate::prog::{self, Problem, Program};
use crate::theme::{self, Accent, Mode, Theme};
use eframe::egui;
use egui::{
    Align, Align2, Button, Context, Frame, Id, Key, KeyboardShortcut, Layout, Margin, Modifiers,
    Order, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2,
};
use std::time::{Duration, Instant};

use printpdf::{Color, Mm, PdfDocument, Rgb};
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

pub const SAMPLE: &str = concat!(
    "// PseudoRun - write pseudocode, then Run or Step.\n",
    "// Tab indents. Autocomplete appears as you type.\n",
    "// Enter after START, IF, FOR or WHILE adds the closing line.\n",
    "\n",
    "START\n",
    "\tDISPLAY \"Hello, world!\"\n",
    "END\n",
);

pub(crate) const CLOTHING_STORE: &str = concat!(
    "Start\n",
    "Declare userResponse, code, price, sizeWH, sizeTC, quantity, totalPrice, discAmount, finalAmount, addEng\n",
    "Set engCharge = 55.00\n",
    "Prompt 'Do you want to start shopping? (Yes/No)'\n",
    "Read userResponse\n",
    "IF (userResponse == 'Yes')\n",
    "	Display 'Welcome to Online Clothing Store!'\n",
    "	Display '======= Clothing Catalogue =========='\n",
    "	Display '|Code| Item Name | Size | Price (RM)'\n",
    "	Display '| WH | White Hoodie | S, L | 59.00 (S), 79.00 (L)'\n",
    "	Display '| TC | Tweed Cardigan | S, L | 129.00 (S), 100.00 (L)'\n",
    "	Display '| NL | Crystal Necklace | Free | 299.00 (+ 55.00 engraving)'\n",
    "	Prompt 'Enter item code'\n",
    "	Read code\n",
    "	IF (code == 'WH')\n",
    "		Prompt 'Please choose size (S/L):'\n",
    "		Read sizeWH\n",
    "		IF (sizeWH == 'S')\n",
    "			price = 59.00\n",
    "		ELSE IF (sizeWH == 'L')\n",
    "			price = 79.00\n",
    "		ELSE\n",
    "			Display 'Invalid size'\n",
    "		ENDIF\n",
    "	ELSE IF (code == 'TC')\n",
    "		Prompt 'Please choose size (S/L):'\n",
    "		Read sizeTC\n",
    "		IF (sizeTC == 'S')\n",
    "			price = 129.00\n",
    "		ELSE IF (sizeTC == 'L')\n",
    "			price = 100.00\n",
    "		ELSE\n",
    "			Display 'Invalid size'\n",
    "		ENDIF\n",
    "	ELSE IF (code == 'NL')\n",
    "		Prompt 'Add name engraving (Yes/No)'\n",
    "		Read addEng\n",
    "		IF (addEng == 'Yes')\n",
    "			price = 299.00 + engCharge\n",
    "		ELSE\n",
    "			price = 299.00\n",
    "		ENDIF\n",
    "	ELSE\n",
    "		Display 'Invalid item code'\n",
    "	ENDIF\n",
    "	Prompt 'Please enter quantity of the item'\n",
    "	Read quantity\n",
    "	totalPrice = price * quantity\n",
    "	IF (totalPrice >= 50 AND totalPrice < 100)\n",
    "		discAmount = totalPrice * 0.1\n",
    "	ELSE IF (totalPrice >= 100 AND totalPrice < 200)\n",
    "		discAmount = totalPrice * 0.15\n",
    "	ELSE IF (totalPrice >= 200)\n",
    "		discAmount = totalPrice * 0.2\n",
    "	ELSE\n",
    "		discAmount = 0\n",
    "	ENDIF\n",
    "	finalAmount = totalPrice - discAmount\n",
    "	Display 'Original Purchase Amount: RM', totalPrice\n",
    "	Display 'Discount Amount: RM', discAmount\n",
    "	Display 'Final Amount to be Paid: RM', finalAmount\n",
    "ELSE\n",
    "	Display 'Have a great day!'\n",
    "ENDIF\n",
    "END\n",
);

pub const EXAMPLES: &[(&str, &str)] = &[
    (
        "Hello, world!",
        "START\n\tDISPLAY \"Hello, world!\"\nEND\n",
    ),
    (
        "Sum 1 to 10",
        "START\n\tDECLARE total, i\n\n\tSET total = 0\n\n\tFOR i = 1 TO 10, Step 1\n\t\ttotal = total + i\n\tENDFOR\n\n\tDISPLAY \"Sum 1 to 10 = \", total\nEND\n",
    ),
    (
        "FizzBuzz",
        "START\n\tDECLARE n\n\n\tFOR (n = 1; n <= 15; n++)\n\t\tIF (n % 15 == 0)\n\t\t\tDISPLAY \"FizzBuzz\"\n\t\tELSE IF (n % 3 == 0)\n\t\t\tDISPLAY \"Fizz\"\n\t\tELSE IF (n % 5 == 0)\n\t\t\tDISPLAY \"Buzz\"\n\t\tELSE\n\t\t\tDISPLAY n\n\t\tENDIF\n\tENDFOR\nEND\n",
    ),
    (
        "Ask for a name",
        "START\n\tDECLARE name\n\n\tPROMPT \"Your name? \"\n\tREAD name\n\tDISPLAY \"Hello, \" + name + \"!\"\nEND\n",
    ),
    (
        "Countdown",
        "START\n\tDECLARE n\n\n\tSET n = 5\n\tWHILE n > 0\n\t\tDISPLAY n\n\t\tn = n - 1\n\tENDWHILE\n\n\tDISPLAY \"Liftoff!\"\nEND\n",
    ),
    ("Online clothing store", CLOTHING_STORE),
];

/// Which inspector page is open. State, reference and settings never share a column.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PanelTab {
    Variables,
    Reference,
    Settings,
}

impl PanelTab {
    pub const ALL: [PanelTab; 3] = [PanelTab::Variables, PanelTab::Reference, PanelTab::Settings];

    pub fn label(self) -> &'static str {
        match self {
            PanelTab::Variables => "Variables",
            PanelTab::Reference => "Reference",
            PanelTab::Settings => "Settings",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub mode: Mode,
    pub accent: Accent,
    pub editor_font: f32,
    pub show_line_numbers: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: Mode::Paper,
            accent: Accent::Vermilion,
            editor_font: 13.5,
            show_line_numbers: true,
        }
    }
}

struct Toast {
    text: String,
    error: bool,
    born: Instant,
}

pub struct App {
    pub source: String,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub machine: Option<Machine>,
    pub continuous: bool,
    pub resume_after_input: bool,
    pub input_text: String,
    pub focus_input: bool,
    pub focus_editor: bool,
    pub settings: Settings,
    pub problem: Option<Problem>,
    pub cursor: (usize, usize),
    pub completion: Option<Completion>,
    /// Set by Ctrl+Space so the list can open before a word is typed.
    pub force_completion: bool,
    pub console_open: bool,
    pub console_height: f32,
    /// The height actually shown this frame, eased towards `console_height`.
    pub console_shown: f32,
    /// Every state the run has passed through, so the progress bar can scrub it.
    pub trace: Vec<Snapshot>,
    pub trace_at: usize,
    pub caret: Option<SmoothCaret>,
    pub custom_font_name: Option<String>,
    pub panel_tab: PanelTab,
    compiled: Option<Program>,
    toast: Option<Toast>,
    applied_theme: Option<(Mode, Accent)>,
    titlebar_dark: Option<bool>,
    last_title: String,
    pub main_rect: Rect,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        let settings = Settings::default();
        theme::apply(&cc.egui_ctx, &Theme::new(settings.mode, settings.accent));
        let source = SAMPLE.to_string();
        let parsed = prog::parse(&source);
        let problem = parsed.as_ref().err().cloned();
        let compiled = parsed.ok();
        App {
            source,
            path: None,
            dirty: false,
            machine: None,
            continuous: false,
            resume_after_input: false,
            input_text: String::new(),
            focus_input: false,
            focus_editor: true,
            settings,
            problem,
            cursor: (1, 1),
            completion: None,
            force_completion: false,
            console_open: true,
            console_height: 168.0,
            console_shown: 168.0,
            trace: Vec::new(),
            trace_at: 0,
            caret: None,
            custom_font_name: None,
            panel_tab: PanelTab::Variables,
            compiled,
            toast: None,
            applied_theme: Some((settings.mode, settings.accent)),
            titlebar_dark: None,
            last_title: String::new(),
            main_rect: Rect::NOTHING,
        }
    }

    pub fn document_name(&self) -> String {
        self.path
            .as_deref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled.pseudo".to_string())
    }

    pub fn line_count(&self) -> usize {
        self.source.lines().count().max(1)
    }

    pub fn import_editor_font(&mut self, ctx: &Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Fonts", &["ttf", "otf"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read(&path) {
            Ok(bytes) => {
                let name = path
                    .file_stem()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Custom font".to_string());
                theme::install_editor_font(ctx, bytes);
                self.custom_font_name = Some(name.clone());
                self.toast(format!("Code font: {name}"), false);
            }
            Err(e) => self.toast(format!("Could not read the font: {e}"), true),
        }
    }

    pub fn toast(&mut self, text: impl Into<String>, error: bool) {
        self.toast = Some(Toast {
            text: text.into(),
            error,
            born: Instant::now(),
        });
    }

    pub fn source_changed(&mut self) {
        self.dirty = true;
        self.stop_run();
        self.reparse();
    }

    fn reparse(&mut self) {
        match prog::parse(&self.source) {
            Ok(program) => {
                self.compiled = Some(program);
                self.problem = None;
            }
            Err(problem) => {
                self.compiled = None;
                self.problem = Some(problem);
            }
        }
    }

    pub fn stop_run(&mut self) {
        self.machine = None;
        self.continuous = false;
        self.resume_after_input = false;
        self.trace.clear();
        self.trace_at = 0;
    }

    /// Records the current state so the scrubber can return to it later.
    fn record_step(&mut self) {
        // shortcut: the trail stops at 4000 steps to bound memory, raise it if long runs need scrubbing
        if self.trace.len() >= 4000 {
            return;
        }
        // Stepping on from a rewound point replaces the rest of the old trail.
        self.trace.truncate(self.trace_at + 1);
        if let Some(m) = &self.machine {
            self.trace.push(m.snapshot());
            self.trace_at = self.trace.len() - 1;
        }
    }

    /// Jumps the run to a recorded step, leaving it paused there.
    pub fn scrub_to(&mut self, at: usize) {
        if self.trace.is_empty() {
            return;
        }
        let at = at.min(self.trace.len() - 1);
        let snapshot = self.trace[at].clone();
        let Some(m) = &mut self.machine else { return };
        m.restore(&snapshot);
        self.trace_at = at;
        self.continuous = false;
        self.resume_after_input = m.status == Status::WaitingInput;
        self.focus_input = m.status == Status::WaitingInput;
    }

    fn ensure_machine(&mut self) -> bool {
        if let Some(problem) = &self.problem {
            self.toast(format!("Fix line {} before running.", problem.line), true);
            return false;
        }
        let Some(program) = &self.compiled else {
            self.toast("Nothing to run yet.", true);
            return false;
        };
        let restart = self
            .machine
            .as_ref()
            .map(|m| matches!(m.status, Status::Finished | Status::Error))
            .unwrap_or(true);
        if restart {
            self.machine = Some(Machine::new(program.clone()));
            self.input_text.clear();
            self.input_focus_reset();
            self.resume_after_input = false;
            self.trace.clear();
            self.trace_at = 0;
            self.record_step();
        }
        true
    }

    fn input_focus_reset(&mut self) {
        self.focus_input = false;
    }

    pub fn do_step(&mut self) {
        if self
            .machine
            .as_ref()
            .map(|m| m.status == Status::WaitingInput)
            .unwrap_or(false)
        {
            return;
        }
        if !self.ensure_machine() {
            return;
        }
        self.continuous = false;
        if let Some(m) = &mut self.machine {
            m.step();
            if m.status == Status::WaitingInput {
                self.focus_input = true;
            }
        }
        self.record_step();
    }

    pub fn run_continuous(&mut self) {
        if self
            .machine
            .as_ref()
            .map(|m| m.status == Status::WaitingInput)
            .unwrap_or(false)
        {
            return;
        }
        if !self.ensure_machine() {
            return;
        }
        self.continuous = true;
    }

    fn tick_run(&mut self, ctx: &Context) {
        if !self.continuous {
            return;
        }
        let mut stop = false;
        let mut snapshots = Vec::new();
        if let Some(m) = &mut self.machine {
            for _ in 0..500 {
                if m.status != Status::Running {
                    break;
                }
                m.step();
                snapshots.push(m.snapshot());
            }
            match m.status {
                Status::Running => {}
                Status::WaitingInput => {
                    self.focus_input = true;
                    self.resume_after_input = true;
                    stop = true;
                }
                _ => stop = true,
            }
        } else {
            stop = true;
        }
        if !snapshots.is_empty() {
            self.trace.truncate(self.trace_at + 1);
            let room = 4000usize.saturating_sub(self.trace.len());
            self.trace.extend(snapshots.into_iter().take(room));
            self.trace_at = self.trace.len().saturating_sub(1);
        }
        if stop {
            self.continuous = false;
        }
        ctx.request_repaint();
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::S))) {
            self.save(false);
        }
        if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::P))) {
            self.export();
        }
        if ctx.input_mut(|i| {
            i.consume_shortcut(&KeyboardShortcut::new(
                Modifiers::CTRL | Modifiers::SHIFT,
                Key::S,
            ))
        }) {
            self.save(true);
        }
        if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::O))) {
            self.open();
        }
        if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::N))) {
            self.new_document();
        }
        if ctx.input(|i| i.key_pressed(Key::F5))
            || ctx.input_mut(|i| {
                i.consume_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::Enter))
            })
        {
            self.run_continuous();
        }
        if ctx.input(|i| i.key_pressed(Key::F10)) {
            self.do_step();
        }
    }

    fn new_document(&mut self) {
        if !self.confirm_discard() {
            return;
        }
        self.source = SAMPLE.to_string();
        self.path = None;
        self.dirty = false;
        self.stop_run();
        self.reparse();
        self.focus_editor = true;
        self.cursor = (1, 1);
        self.completion = None;
        self.toast("New program.", false);
    }

    pub fn load_example(&mut self, source: &str, name: &str) {
        if !self.confirm_discard() {
            return;
        }
        self.source = source.to_string();
        self.path = None;
        self.dirty = true;
        self.stop_run();
        self.reparse();
        self.focus_editor = true;
        self.cursor = (1, 1);
        self.completion = None;
        self.toast(format!("Loaded example: {name}"), false);
    }

    fn confirm_discard(&self) -> bool {
        if !self.dirty {
            return true;
        }
        rfd::MessageDialog::new()
            .set_title("Discard unsaved changes?")
            .set_description("This program has changes that are not saved.")
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            == rfd::MessageDialogResult::Yes
    }

    fn open(&mut self) {
        if !self.confirm_discard() {
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Pseudocode", &["pseudo", "txt"])
            .add_filter("All files", &["*"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(source) => {
                self.source = source;
                self.path = Some(path);
                self.dirty = false;
                self.stop_run();
                self.reparse();
                self.focus_editor = true;
                self.cursor = (1, 1);
                self.completion = None;
                if let Some(problem) = &self.problem {
                    self.toast(
                        format!("Opened. Fix the problem on line {}.", problem.line),
                        true,
                    );
                } else {
                    self.toast("Program opened.", false);
                }
            }
            Err(e) => self.toast(format!("Could not read the file: {e}"), true),
        }
    }

    fn save(&mut self, save_as: bool) {
        let path = if save_as || self.path.is_none() {
            let suggested = if self.path.is_some() {
                self.document_name()
            } else {
                "program.pseudo".to_string()
            };
            let Some(mut chosen) = rfd::FileDialog::new()
                .add_filter("Pseudocode", &["pseudo", "txt"])
                .set_file_name(suggested)
                .save_file()
            else {
                return;
            };
            if chosen.extension().is_none() {
                chosen.set_extension("pseudo");
            }
            chosen
        } else {
            self.path.clone().unwrap()
        };
        match std::fs::write(&path, &self.source) {
            Ok(()) => {
                self.path = Some(path);
                self.dirty = false;
                self.toast("Saved.", false);
            }
            Err(e) => self.toast(format!("Could not save: {e}"), true),
        }
    }

    /// Save dialog offering both the source and a PDF of it.
    fn export(&mut self) {
        let stem = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "program".to_string());

        let Some(mut chosen) = rfd::FileDialog::new()
            .add_filter("PDF document", &["pdf"])
            .add_filter("Pseudocode", &["pseudo", "txt"])
            .set_file_name(format!("{stem}.pdf"))
            .save_file()
        else {
            return;
        };

        let pdf = chosen
            .extension()
            .map(|e| e.eq_ignore_ascii_case("pdf"))
            .unwrap_or(true);
        if pdf {
            if chosen.extension().is_none() {
                chosen.set_extension("pdf");
            }
            let theme = Theme::new(self.settings.mode, self.settings.accent);
            match write_pdf(&chosen, &self.document_name(), &self.source, &theme) {
                Ok(()) => self.toast("Exported PDF.", false),
                Err(e) => self.toast(format!("Could not export PDF: {e}"), true),
            }
        } else {
            match std::fs::write(&chosen, &self.source) {
                Ok(()) => self.toast("Saved.", false),
                Err(e) => self.toast(format!("Could not save: {e}"), true),
            }
        }
    }

    /// The run trail as a draggable bar: drag it to review any earlier step.
    fn scrubber_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let rect = ui.max_rect();
        ui.painter().hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(1.0_f32, theme.hairline),
        );
        let total = self.trace.len().saturating_sub(1).max(1);
        let at = self.trace_at.min(total);
        let line = match self.machine.as_ref() {
            Some(m) if m.status == Status::Finished => "done".to_string(),
            Some(m) => m
                .active_line
                .map(|l| format!("line {l}"))
                .unwrap_or_else(|| "start".to_string()),
            None => "start".to_string(),
        };

        ui.horizontal_centered(|ui| {
            ui.add_space(theme::EDGE);
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(
                RichText::new(format!("Step {at} of {total}"))
                    .font(theme::mono(11.5))
                    .color(theme.text),
            );
            ui.add_space(16.0);

            let width = (ui.available_width() - 96.0).max(80.0);
            let (area, response) =
                ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::click_and_drag());
            let track = Rect::from_center_size(area.center(), Vec2::new(area.width(), 6.0));
            let target = at as f32 / total as f32;
            let shown = ui
                .ctx()
                .animate_value_with_time(Id::new("scrub_fill"), target, 0.12)
                .clamp(0.0_f32, 1.0_f32);

            let painter = ui.painter();
            painter.rect_filled(track, Rounding::same(3.0), theme.raised);
            let filled =
                Rect::from_min_size(track.min, Vec2::new(track.width() * shown, track.height()));
            painter.rect_filled(filled, Rounding::same(3.0), theme.accent);
            let knob = Pos2::new(track.left() + track.width() * shown, track.center().y);
            painter.circle_filled(knob, 5.0, theme.accent);
            painter.circle_filled(knob, 2.2, theme.accent_text);

            if (response.dragged() || response.clicked() || response.is_pointer_button_down_on())
                && let Some(pos) = response
                    .interact_pointer_pos()
                    .or_else(|| response.hover_pos())
            {
                let t = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
                self.scrub_to((t * total as f32).round() as usize);
            }
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(theme::EDGE);
                ui.label(
                    RichText::new(line)
                        .font(theme::mono(10.5))
                        .color(theme.muted),
                );
            });
        });
    }

    /// The window's one control strip: identity on the left, actions on the right.
    fn toolbar_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let rect = ui.max_rect();
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0_f32, theme.hairline),
        );
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal_centered(|ui| {
            ui.add_space(theme::EDGE);
            logo(ui, theme);
            ui.add_space(10.0);
            ui.label(
                RichText::new("PseudoRun")
                    .font(theme::semibold(13.5))
                    .color(theme.text),
            );
            ui.add_space(15.0);
            chrome::vrule(ui, theme, 18.0);
            ui.add_space(15.0);
            if self.dirty {
                chrome::status_dot(ui, theme.accent);
                ui.add_space(7.0);
            }
            let document = ui.label(
                RichText::new(self.document_name())
                    .font(theme::mono(11.5))
                    .color(theme.muted),
            );
            if self.dirty {
                document.on_hover_text("Unsaved changes");
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(theme::EDGE - 2.0);
                self.run_controls(ui, theme);
                ui.add_space(13.0);
                chrome::vrule(ui, theme, 20.0);
                ui.add_space(7.0);
                if chrome::icon_button(ui, theme, Icon::Save, "Save (Ctrl+S)", true).clicked() {
                    self.save(false);
                }
                if chrome::icon_button(
                    ui,
                    theme,
                    Icon::Export,
                    "Export as PDF or pseudocode (Ctrl+P)",
                    true,
                )
                .clicked()
                {
                    self.export();
                }
                if chrome::icon_button(ui, theme, Icon::Open, "Open a program (Ctrl+O)", true)
                    .clicked()
                {
                    self.open();
                }
                if chrome::icon_button(ui, theme, Icon::New, "New program (Ctrl+N)", true).clicked() {
                    self.new_document();
                }
                ui.add_space(6.0);
                chrome::vrule(ui, theme, 20.0);
                ui.add_space(4.0);
                self.examples_menu(ui, theme);
            });
        });
    }

    /// Transport for a run: stop, one line, then the one accented action.
    fn run_controls(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let waiting = self
            .machine
            .as_ref()
            .map(|m| m.status == Status::WaitingInput)
            .unwrap_or(false);
        let has_run = self.machine.is_some();
        // The toolbar lays out right to left, so the group gets an explicit
        // left-to-right child instead of inheriting the mirrored direction.
        let width = if has_run { 170.0 } else { 139.0 };
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::hover());
        ui.painter().rect(
            rect,
            Rounding::same(theme::RADIUS_CONTROL + 2.0),
            theme.raised,
            Stroke::new(1.0_f32, theme.hairline),
        );
        let mut inner = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink(3.0))
                .layout(Layout::left_to_right(Align::Center)),
        );
        inner.spacing_mut().item_spacing.x = 3.0;
        let ui = &mut inner;
        if has_run
            && chrome::icon_button(ui, theme, Icon::Stop, "Stop and clear the run", true).clicked()
        {
            self.stop_run();
        }
        if chrome::ghost_button(ui, theme, "Step", Vec2::new(54.0, 28.0), !waiting)
            .on_hover_text("Run one line (F10)")
            .clicked()
        {
            self.do_step();
        }
        let (icon, label, tip) = if self.continuous {
            (Icon::Pause, "Pause", "Pause the run")
        } else {
            (Icon::Play, "Run", "Run the program (F5 or Ctrl+Enter)")
        };
        if chrome::accent_action(ui, theme, icon, label, Vec2::new(76.0, 28.0), !waiting)
            .on_hover_text(tip)
            .clicked()
        {
            if self.continuous {
                self.continuous = false;
            } else {
                self.run_continuous();
            }
        }
    }

    /// A flat menu trigger: starting from an example is a secondary action here.
    fn examples_menu(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        ui.scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
            widgets.inactive.bg_stroke = Stroke::NONE;
            widgets.hovered.weak_bg_fill = theme.hover;
            widgets.hovered.bg_stroke = Stroke::NONE;
            widgets.active.weak_bg_fill = theme.hover;
            widgets.active.bg_stroke = Stroke::NONE;
            ui.menu_button(
                RichText::new("Examples")
                    .font(theme::sans(12.0))
                    .color(theme.muted),
                |ui| {
                    ui.set_min_width(210.0);
                    chrome::overline(ui, theme, "Start from an example");
                    ui.add_space(5.0);
                    for (name, code) in EXAMPLES {
                        let row = Button::new(RichText::new(*name).font(theme::sans(12.0)))
                            .frame(false)
                            .min_size(Vec2::new(210.0, 26.0));
                        if ui.add(row).clicked() {
                            self.load_example(code, name);
                            ui.close_menu();
                        }
                    }
                },
            );
        });
    }

    /// Bottom edge: where the caret is, what the run is doing, what this file is.
    fn statusbar_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let rect = ui.max_rect();
        ui.painter().hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(1.0_f32, theme.hairline),
        );
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal_centered(|ui| {
            ui.add_space(theme::EDGE);
            status_text(
                ui,
                theme,
                format!("Ln {}, Col {}", self.cursor.0, self.cursor.1),
            );
            ui.add_space(9.0);
            status_sep(ui, theme);
            ui.add_space(9.0);
            let lines = self.line_count();
            status_text(
                ui,
                theme,
                format!("{lines} {}", if lines == 1 { "line" } else { "lines" }),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(theme::EDGE);
                status_text(ui, theme, self.settings.mode.label().to_string());
                ui.add_space(9.0);
                status_sep(ui, theme);
                ui.add_space(9.0);
                status_text(ui, theme, "Pseudocode".to_string());
                if let Some((name, ty)) = self.type_hint(&crate::editor::source_types(&self.source)) {
                    ui.add_space(9.0);
                    status_sep(ui, theme);
                    ui.add_space(9.0);
                    ui.label(
                        RichText::new(format!("{name} : {ty}"))
                            .font(theme::mono(10.5))
                            .color(theme.muted),
                    )
                    .on_hover_text("Inferred type at the cursor");
                }
            });
        });
    }

    pub(crate) fn status_label(&self, theme: &Theme) -> (&'static str, egui::Color32) {
        if self.problem.is_some() {
            return ("Problem", theme.error);
        }
        match &self.machine {
            None => ("Idle", theme.muted),
            Some(m) => match m.status {
                Status::Running if self.continuous => ("Running", theme.ok),
                Status::Running if m.steps == 0 => ("Ready", theme.warn),
                Status::Running => ("Paused", theme.warn),
                Status::WaitingInput => ("Input needed", theme.warn),
                Status::Finished => ("Finished", theme.ok),
                Status::Error => ("Error", theme.error),
            },
        }
    }

    fn show_toast(&mut self, ctx: &Context, theme: &Theme) {
        // One of the few places motion is earned: a message that would otherwise pop.
        const IN: f32 = 0.18;
        const LIFE: f32 = 4.0;
        const OUT: f32 = 0.14;
        let Some(toast) = &self.toast else { return };
        let age = toast.born.elapsed().as_secs_f32();
        if age > LIFE + OUT {
            self.toast = None;
            return;
        }
        let enter = egui::emath::easing::quadratic_out((age / IN).min(1.0));
        let exit = ((age - LIFE) / OUT).clamp(0.0, 1.0);
        // It rises into place and leaves back down the edge it came from.
        let lift = 8.0 * ((1.0 - enter) + exit);
        let pos = if self.main_rect.is_positive() {
            self.main_rect.center_bottom() - Vec2::new(0.0, 18.0 - lift)
        } else {
            let screen = ctx.screen_rect();
            Pos2::new(screen.center().x, screen.bottom() - 230.0 + lift)
        };
        egui::Area::new(Id::new("toast"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .pivot(Align2::CENTER_BOTTOM)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_opacity(enter * (1.0 - exit));
                theme
                    .card()
                    .inner_margin(Margin::symmetric(14.0, 9.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (mark, color) = if toast.error {
                                (Icon::Problem, theme.error)
                            } else {
                                (Icon::Check, theme.ok)
                            };
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                            chrome::paint(ui.painter(), rect, mark, color);
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(&toast.text)
                                    .font(theme::sans(12.5))
                                    .color(if toast.error { theme.error } else { theme.text }),
                            );
                        });
                    });
            });
        let settling = age < IN || age >= LIFE;
        ctx.request_repaint_after(Duration::from_millis(if settling { 16 } else { 120 }));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        let theme = Theme::new(self.settings.mode, self.settings.accent);
        if self.applied_theme != Some((self.settings.mode, self.settings.accent)) {
            theme::apply(ctx, &theme);
            self.applied_theme = Some((self.settings.mode, self.settings.accent));
        }
        #[cfg(windows)]
        titlebar_theme(frame, theme.mode == Mode::Graphite, &mut self.titlebar_dark);

        let title = format!(
            "{}{} — PseudoRun",
            self.document_name(),
            if self.dirty { " *" } else { "" }
        );
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }

        self.tick_run(ctx);
        self.handle_shortcuts(ctx);

        egui::TopBottomPanel::top("topbar")
            .exact_height(theme::TOOLBAR_H)
            .frame(Frame::none().fill(theme.bg))
            .show(ctx, |ui| self.toolbar_ui(ui, &theme));

        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(theme::STATUS_H)
            .frame(Frame::none().fill(theme.bg))
            .show(ctx, |ui| self.statusbar_ui(ui, &theme));

        let inspector = egui::SidePanel::right("inspector")
            .exact_width(316.0)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(theme.bg)
                    .inner_margin(Margin::symmetric(18.0, 0.0)),
            )
            .show(ctx, |ui| self.panel_ui(ui, &theme));
        // One hairline separates the inspector from the editor and the console.
        let seam = inspector.response.rect;
        ctx.layer_painter(egui::LayerId::background()).vline(
            seam.left() + 0.5,
            seam.y_range(),
            Stroke::new(1.0_f32, theme.hairline),
        );

        let waiting_input = self
            .machine
            .as_ref()
            .map(|m| m.status == Status::WaitingInput)
            .unwrap_or(false);
        let console_target = if self.console_open {
            self.console_height
                .min((ctx.screen_rect().height() * 0.6).max(160.0))
        } else if waiting_input {
            86.0
        } else {
            38.0
        };
        // Collapsing and expanding is an accordion: the header stays put and the
        // body grows out of it, instead of the whole strip teleporting.
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
        self.console_shown += (console_target - self.console_shown) * (1.0 - (-dt / 0.055).exp());
        if (console_target - self.console_shown).abs() < 0.5 {
            self.console_shown = console_target;
        } else {
            ctx.request_repaint();
        }
        let console_height = self.console_shown;
        egui::TopBottomPanel::bottom("console")
            .exact_height(console_height)
            .resizable(false)
            .frame(Frame::none().fill(theme.bg))
            .show(ctx, |ui| {
                self.console_ui(ui, &theme);
                let r = ui.max_rect();
                ui.painter().hline(
                    r.x_range(),
                    r.top() + 0.5,
                    Stroke::new(1.0_f32, theme.hairline),
                );
            });

        if self.trace.len() > 1 {
            egui::TopBottomPanel::bottom("scrubber")
                .exact_height(44.0)
                .resizable(false)
                .frame(Frame::none().fill(theme.bg))
                .show(ctx, |ui| self.scrubber_ui(ui, &theme));
        }

        egui::CentralPanel::default()
            .frame(Frame::none().fill(theme.panel))
            .show(ctx, |ui| self.editor_ui(ui, &theme));

        self.show_toast(ctx, &theme);
    }
}

/// Windows draws the caption itself, so a light app in a dark-title-bar frame
/// reads as unthemed. Match it to the mode; best effort on older Windows.
#[cfg(windows)]
fn titlebar_theme(frame: &eframe::Frame, dark: bool, applied: &mut Option<bool>) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    if *applied == Some(dark) {
        return;
    }
    let Ok(handle) = frame.window_handle() else { return };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const i32, size: u32) -> i32;
    }
    // DWMWA_USE_IMMERSIVE_DARK_MODE, ignored on Windows 10 builds before 20H1.
    const USE_DARK_MODE: u32 = 20;
    let value: i32 = dark as i32;
    let size = std::mem::size_of::<i32>() as u32;
    unsafe {
        DwmSetWindowAttribute(win32.hwnd.get(), USE_DARK_MODE, &value, size);
    }
    *applied = Some(dark);
}

/// Two program steps joined by a connector: the mark reads at 22 px.
fn logo(ui: &mut egui::Ui, theme: &Theme) {
    let (response, painter) = ui.allocate_painter(Vec2::new(22.0, 22.0), Sense::hover());
    let r = response.rect;
    let a = theme.accent;
    let top = Rect::from_center_size(r.center() + Vec2::new(-4.0, -5.0), Vec2::new(11.0, 6.5));
    let bottom = Rect::from_center_size(r.center() + Vec2::new(4.0, 5.5), Vec2::new(11.0, 6.5));
    painter.rect(top, Rounding::same(2.0), a, Stroke::NONE);
    painter.rect(bottom, Rounding::same(2.0), a, Stroke::NONE);
    let start = Pos2::new(top.center().x, top.bottom());
    let elbow = Pos2::new(bottom.center().x, top.bottom() + 4.5);
    painter.line_segment([start, elbow], Stroke::new(1.5_f32, a));
    painter.line_segment(
        [elbow, Pos2::new(bottom.center().x, bottom.top())],
        Stroke::new(1.5_f32, a),
    );
}

fn status_text(ui: &mut egui::Ui, theme: &Theme, text: String) {
    ui.label(
        RichText::new(text)
            .font(theme::mono(10.5))
            .color(theme.muted),
    );
}

fn status_sep(ui: &mut egui::Ui, theme: &Theme) {
    ui.label(
        RichText::new("·")
            .font(theme::sans(10.5))
            .color(theme::alpha(theme.faint, 150)),
    );
}

fn pdf_color(color: egui::Color32) -> Color {
    Color::Rgb(Rgb::new(
        color.r() as f32 / 255.0,
        color.g() as f32 / 255.0,
        color.b() as f32 / 255.0,
        None,
    ))
}

/// A4 PDF in the app's own typeface and palette, with line numbers like the editor.
fn write_pdf(path: &Path, title: &str, source: &str, theme: &Theme) -> Result<(), String> {
    const PAGE_W: f32 = 210.0; // A4
    const PAGE_H: f32 = 297.0;
    const MARGIN_L: f32 = 26.0;
    const MARGIN_R: f32 = 16.0;
    const TOP: f32 = 24.0;
    const BOTTOM: f32 = 20.0;
    const FONT_PT: f32 = 9.0;
    const LINE_MM: f32 = 4.7;
    const CHAR_MM: f32 = 1.9; // IBM Plex Mono advance at 9pt
    const NUM_PT: f32 = 7.5;
    const NUM_MM: f32 = 1.58;
    let cols = (((PAGE_W - MARGIN_L - MARGIN_R) / CHAR_MM) as usize).max(20);

    let (doc, page, layer) = PdfDocument::new(title, Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
    let font = doc
        .add_external_font(&include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf")[..])
        .map_err(|e| e.to_string())?;

    let mut current = doc.get_page(page).get_layer(layer);
    let mut y = PAGE_H - TOP;

    current.set_fill_color(pdf_color(theme.text));
    current.use_text(title, 12.0, Mm(MARGIN_L), Mm(y), &font);
    y -= 10.0;

    for (index, line) in source.lines().enumerate() {
        // Each character keeps its syntax colour, then wraps into page-wide rows.
        let expanded = line.replace('\t', "    ");
        let mut cells: Vec<(char, egui::Color32)> = Vec::new();
        for (run, color) in crate::editor::line_colors(&expanded, theme) {
            cells.extend(run.chars().map(|c| (c, color)));
        }

        let rows: Vec<&[(char, egui::Color32)]> = if cells.is_empty() {
            vec![&[]]
        } else {
            cells.chunks(cols).collect()
        };

        for (row_index, row) in rows.iter().enumerate() {
            if y < BOTTOM {
                let (p, l) = doc.add_page(Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
                current = doc.get_page(p).get_layer(l);
                y = PAGE_H - TOP;
            }
            if row_index == 0 {
                let number = (index + 1).to_string();
                let x = MARGIN_L - 3.0 - number.chars().count() as f32 * NUM_MM;
                current.set_fill_color(pdf_color(theme.faint));
                current.use_text(number, NUM_PT, Mm(x), Mm(y), &font);
            }

            let mut x = MARGIN_L;
            let mut i = 0usize;
            while i < row.len() {
                let color = row[i].1;
                let start = i;
                while i < row.len() && row[i].1 == color {
                    i += 1;
                }
                let text: String = row[start..i].iter().map(|c| c.0).collect();
                if !text.trim().is_empty() {
                    current.set_fill_color(pdf_color(color));
                    current.use_text(text, FONT_PT, Mm(x), Mm(y), &font);
                }
                x += (i - start) as f32 * CHAR_MM;
            }
            y -= LINE_MM;
        }
    }

    let file = File::create(path).map_err(|e| e.to_string())?;
    doc.save(&mut BufWriter::new(file))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_export_embeds_the_editor_font() {
        let path = std::env::temp_dir().join("pseudorun_export_test.pdf");
        let theme = Theme::new(Mode::Paper, Accent::Vermilion);
        write_pdf(
            &path,
            "untitled.pseudo",
            "Start\n\tOutput \"hi\"\nEnd\n",
            &theme,
        )
        .unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(bytes.starts_with(b"%PDF"));
        // The old built-in Courier file was a couple of KB; an embedded Plex Mono is far larger.
        assert!(bytes.len() > 10_000, "pdf too small: {}", bytes.len());
    }
}
