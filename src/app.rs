use crate::editor::{Completion, SmoothCaret};
use crate::interp::{Machine, Status};
use crate::prog::{self, Problem, Program};
use crate::theme::{self, Accent, Mode, Theme};
use eframe::egui;
use egui::{
    Align, Align2, Button, Context, Frame, Id, Key, KeyboardShortcut, Layout, Margin, Modifiers,
    Order, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2,
};
use std::time::{Duration, Instant};

use printpdf::{BuiltinFont, Mm, PdfDocument};
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

pub const SAMPLE: &str = "// PseudoRun - write pseudocode, then Run or Step.
// Tab indents. Autocomplete appears as you type.
// Enter after Start, If, For or While adds the closing line.

Output \"Hello, world!\"
";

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
    ("Hello, world!", "Output \"Hello, world!\"\n"),
    (
        "Sum 1 to 10",
        "Integer total = 0\n\nFor Integer i = 1 to 10\n	total = total + i\nEndFor\n\nOutput \"Sum 1 to 10 = \" & total\n",
    ),
    (
        "FizzBuzz",
        "For Integer n = 1 to 15\n	If n % 15 = 0\n		Output \"FizzBuzz\"\n	ElseIf n % 3 = 0\n		Output \"Fizz\"\n	ElseIf n % 5 = 0\n		Output \"Buzz\"\n	Else\n		Output n\n	EndIf\nEndFor\n",
    ),
    (
        "Ask for a name",
        "Input \"Your name? \", name\nOutput \"Hello, \" & name & \"!\"\n",
    ),
    (
        "Countdown",
        "Integer n = 5\n\nWhile n > 0\n	Output n\n	n = n - 1\nEndWhile\n\nOutput \"Liftoff!\"\n",
    ),
    ("Online clothing store", CLOTHING_STORE),
];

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
    pub caret: Option<SmoothCaret>,
    pub custom_font_name: Option<String>,
    compiled: Option<Program>,
    toast: Option<Toast>,
    applied_theme: Option<(Mode, Accent)>,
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
            caret: None,
            custom_font_name: None,
            compiled,
            toast: None,
            applied_theme: Some((settings.mode, settings.accent)),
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
        if let Some(m) = &mut self.machine {
            m.run(500);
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
            self.export_pdf();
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

    fn export_pdf(&mut self) {
        let suggested = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| format!("{}.pdf", s.to_string_lossy()))
            .unwrap_or_else(|| "program.pdf".to_string());

        let Some(mut chosen) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name(suggested)
            .save_file()
        else {
            return;
        };
        if chosen.extension().is_none() {
            chosen.set_extension("pdf");
        }

        match write_pdf(&chosen, &self.document_name(), &self.source) {
            Ok(()) => self.toast("Exported PDF.", false),
            Err(e) => self.toast(format!("Could not export PDF: {e}"), true),
        }
    }

    fn topbar_ui(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let rect = ui.max_rect();
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0_f32, theme.hairline),
        );
        ui.horizontal_centered(|ui| {
            logo(ui, theme);
            ui.add_space(2.0);
            ui.label(RichText::new("PseudoRun").font(theme::semibold(15.0)));
            ui.add_space(2.0);
            ui.label(
                RichText::new("·")
                    .font(theme::sans(12.0))
                    .color(theme.faint),
            );
            ui.label(
                RichText::new(self.document_name())
                    .font(theme::mono(11.5))
                    .color(theme.muted),
            );
            if self.dirty {
                ui.label(
                    RichText::new("•")
                        .font(theme::sans(14.0))
                        .color(theme.accent),
                )
                .on_hover_text("Unsaved changes");
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let waiting = self
                    .machine
                    .as_ref()
                    .map(|m| m.status == Status::WaitingInput)
                    .unwrap_or(false);

                let run_label = if self.continuous { "Pause" } else { "Run" };
                let run = ui.add_enabled(!waiting, primary_button(run_label, theme));
                if run.on_hover_text("Run (F5 or Ctrl+Enter)").clicked() {
                    if self.continuous {
                        self.continuous = false;
                    } else {
                        self.run_continuous();
                    }
                }
                let step = ui.add_enabled(!waiting && !self.continuous, soft_button("Step", theme));
                if step.on_hover_text("Run one line (F10)").clicked() {
                    self.do_step();
                }
                let has_run = self.machine.is_some();
                let stop = ui.add_enabled(has_run, soft_button("Stop", theme));
                if stop.on_hover_text("Stop and clear the run").clicked() {
                    self.stop_run();
                }

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                if ui
                    .add(soft_button("Save", theme))
                    .on_hover_text("Save (Ctrl+S)")
                    .clicked()
                {
                    self.save(false);
                }

                if ui
                    .add(soft_button("PDF", theme))
                    .on_hover_text("Export as PDF (Ctrl+P)")
                    .clicked()
                {
                    self.export_pdf();
                }

                if ui
                    .add(soft_button("Open", theme))
                    .on_hover_text("Open (Ctrl+O)")
                    .clicked()
                {
                    self.open();
                }
                if ui
                    .add(soft_button("New", theme))
                    .on_hover_text("New program (Ctrl+N)")
                    .clicked()
                {
                    self.new_document();
                }
            });
        });
    }

    fn show_toast(&mut self, ctx: &Context, theme: &Theme) {
        let Some(toast) = &self.toast else { return };
        if toast.born.elapsed() > Duration::from_secs(4) {
            self.toast = None;
            return;
        }
        let pos = if self.main_rect.is_positive() {
            self.main_rect.center_bottom() - Vec2::new(0.0, 18.0)
        } else {
            let screen = ctx.screen_rect();
            Pos2::new(screen.center().x, screen.bottom() - 230.0)
        };
        egui::Area::new(Id::new("toast"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .pivot(Align2::CENTER_BOTTOM)
            .interactable(false)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(theme.panel)
                    .stroke(Stroke::new(
                        1.0_f32,
                        if toast.error {
                            theme.error
                        } else {
                            theme.hairline
                        },
                    ))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::symmetric(14.0, 8.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(&toast.text)
                                .font(theme::sans(12.5))
                                .color(if toast.error { theme.error } else { theme.text }),
                        );
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(120));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let theme = Theme::new(self.settings.mode, self.settings.accent);
        if self.applied_theme != Some((self.settings.mode, self.settings.accent)) {
            theme::apply(ctx, &theme);
            self.applied_theme = Some((self.settings.mode, self.settings.accent));
        }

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
            .exact_height(46.0)
            .frame(Frame::none().fill(theme.panel).inner_margin(Margin {
                left: 16.0,
                right: 12.0,
                top: 0.0,
                bottom: 0.0,
            }))
            .show(ctx, |ui| self.topbar_ui(ui, &theme));

        egui::SidePanel::right("inspector")
            .exact_width(324.0)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(theme.panel)
                    .inner_margin(Margin::symmetric(28.0, 16.0)),
            )
            .show(ctx, |ui| self.panel_ui(ui, &theme));

        let waiting_input = self
            .machine
            .as_ref()
            .map(|m| m.status == Status::WaitingInput)
            .unwrap_or(false);
        let console_height = if self.console_open {
            self.console_height
                .min((ctx.screen_rect().height() * 0.6).max(160.0))
        } else if waiting_input {
            84.0
        } else {
            40.0
        };
        egui::TopBottomPanel::bottom("console")
            .exact_height(console_height)
            .resizable(false)
            .frame(Frame::none().fill(theme.panel))
            .show(ctx, |ui| {
                self.console_ui(ui, &theme);
                let r = ui.max_rect();
                ui.painter().hline(
                    r.x_range(),
                    r.top() + 0.5,
                    Stroke::new(1.0_f32, theme.hairline),
                );
            });

        let central = Frame::none().fill(theme.bg);
        egui::CentralPanel::default()
            .frame(central)
            .show(ctx, |ui| self.editor_ui(ui, &theme));

        self.show_toast(ctx, &theme);
    }
}

pub fn primary_button(label: &str, theme: &Theme) -> Button<'static> {
    Button::new(
        RichText::new(label.to_string())
            .font(theme::semibold(12.5))
            .color(theme.accent_text),
    )
    .fill(theme.accent)
    .stroke(Stroke::NONE)
    .rounding(Rounding::same(7.0))
    .min_size(Vec2::new(0.0, 27.0))
}

pub fn soft_button(label: &str, theme: &Theme) -> Button<'static> {
    Button::new(
        RichText::new(label.to_string())
            .font(theme::sans(12.5))
            .color(theme.text),
    )
    .fill(theme.raised)
    .stroke(Stroke::new(1.0_f32, theme.hairline))
    .rounding(Rounding::same(7.0))
    .min_size(Vec2::new(0.0, 27.0))
}

fn logo(ui: &mut egui::Ui, theme: &Theme) {
    let (response, painter) = ui.allocate_painter(Vec2::new(24.0, 26.0), Sense::hover());
    let r = response.rect;
    let a = theme.accent;
    let top = Rect::from_center_size(r.center() + Vec2::new(-4.5, -5.5), Vec2::new(11.0, 7.0));
    let bottom = Rect::from_center_size(r.center() + Vec2::new(4.5, 6.0), Vec2::new(11.0, 7.0));
    painter.rect(top, Rounding::same(1.5), a, Stroke::NONE);
    painter.rect(bottom, Rounding::same(1.5), a, Stroke::NONE);
    let start = Pos2::new(top.center().x, top.bottom());
    let elbow = Pos2::new(bottom.center().x, top.bottom() + 5.0);
    painter.line_segment([start, elbow], Stroke::new(1.4_f32, a));
    painter.line_segment(
        [elbow, Pos2::new(bottom.center().x, bottom.top())],
        Stroke::new(1.4_f32, a),
    );
}

fn write_pdf(path: &Path, title: &str, source: &str) -> Result<(), String> {
    const PAGE_W: f32 = 210.0; // A4
    const PAGE_H: f32 = 297.0;
    const MARGIN: f32 = 20.0;
    const FONT_PT: f32 = 10.0;
    const LINE_MM: f32 = 5.0;
    const COLS: usize = 80; // Courier 10pt is ~2.12mm per char, so 80 columns fit in 170mm

    let (doc, page, layer) = PdfDocument::new(title, Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
    let font = doc
        .add_builtin_font(BuiltinFont::Courier)
        .map_err(|e| e.to_string())?;

    let mut current = doc.get_page(page).get_layer(layer);
    let mut y = PAGE_H - MARGIN;

    for line in source.lines() {
        // Tabs become spaces, and anything outside Latin-1 becomes '?'
        // because the built-in PDF font can't draw it.
        let chars: Vec<char> = line
            .replace('\t', "    ")
            .chars()
            .map(|c| if (c as u32) < 256 { c } else { '?' })
            .collect();

        let rows: Vec<String> = if chars.is_empty() {
            vec![String::new()]
        } else {
            chars.chunks(COLS).map(|c| c.iter().collect()).collect()
        };

        for row in rows {
            if y < MARGIN {
                let (p, l) = doc.add_page(Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
                current = doc.get_page(p).get_layer(l);
                y = PAGE_H - MARGIN;
            }
            if !row.is_empty() {
                current.use_text(row, FONT_PT, Mm(MARGIN), Mm(y), &font);
            }
            y -= LINE_MM;
        }
    }

    let file = File::create(path).map_err(|e| e.to_string())?;
    doc.save(&mut BufWriter::new(file)).map_err(|e| e.to_string())
}
