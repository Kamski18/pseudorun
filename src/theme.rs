//! Visual language: warm drafting paper and graphite, IBM Plex type.
//!
//! Shape scale, stated once and never broken:
//! panes 10 · controls 7 · chips 5 · tracks 3 · circles for swatches only.

use egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Rounding,
    Shadow, Stroke, TextStyle, Vec2, Visuals,
};

pub const RADIUS_PANE: f32 = 10.0;
pub const RADIUS_CONTROL: f32 = 7.0;
pub const RADIUS_CHIP: f32 = 5.0;

pub const TOOLBAR_H: f32 = 52.0;
pub const STATUS_H: f32 = 26.0;
/// Padding at the outer edge of the window chrome.
pub const EDGE: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Paper,
    Graphite,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Paper, Mode::Graphite];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Paper => "Paper",
            Mode::Graphite => "Graphite",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accent {
    Vermilion,
    Teal,
    Indigo,
    Ochre,
}

impl Accent {
    pub const ALL: [Accent; 4] = [
        Accent::Vermilion,
        Accent::Teal,
        Accent::Indigo,
        Accent::Ochre,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Accent::Vermilion => "Vermilion",
            Accent::Teal => "Teal",
            Accent::Indigo => "Indigo",
            Accent::Ochre => "Ochre",
        }
    }

    pub fn color(self, mode: Mode) -> Color32 {
        match (self, mode) {
            (Accent::Vermilion, Mode::Paper) => c(0xB8, 0x47, 0x2B),
            (Accent::Teal, Mode::Paper) => c(0x2C, 0x6C, 0x5E),
            (Accent::Indigo, Mode::Paper) => c(0x3C, 0x4D, 0x81),
            (Accent::Ochre, Mode::Paper) => c(0x95, 0x66, 0x1E),
            (Accent::Vermilion, Mode::Graphite) => c(0xE0, 0x7A, 0x58),
            (Accent::Teal, Mode::Graphite) => c(0x5B, 0xB8, 0x9D),
            (Accent::Indigo, Mode::Graphite) => c(0x92, 0xA5, 0xE6),
            (Accent::Ochre, Mode::Graphite) => c(0xD9, 0xAE, 0x5C),
        }
    }
}

pub const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub struct Theme {
    pub mode: Mode,
    pub accent: Color32,
    pub accent_text: Color32,
    /// Window chrome: toolbar, inspector, console.
    pub bg: Color32,
    /// The page itself: the editor surface sits above the chrome.
    pub panel: Color32,
    pub raised: Color32,
    /// The selected segment: sits above `raised` in both modes.
    pub thumb: Color32,
    pub hover: Color32,
    pub hairline: Color32,
    pub text: Color32,
    /// Secondary copy that still has to be read.
    pub muted: Color32,
    /// Line numbers, placeholders and rules: never load-bearing text.
    pub faint: Color32,
    pub error: Color32,
    pub error_soft: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub syn_string: Color32,
    pub syn_number: Color32,
    pub syn_builtin: Color32,
    pub shadow: Color32,
}

impl Theme {
    pub fn new(mode: Mode, accent: Accent) -> Theme {
        let accent = accent.color(mode);
        match mode {
            Mode::Paper => Theme {
                mode,
                accent,
                accent_text: c(0xFF, 0xFC, 0xF6),
                // Warm greys only: the desk, then the sheet of paper on it.
                bg: c(0xED, 0xEA, 0xE1),
                panel: c(0xFB, 0xF9, 0xF3),
                raised: c(0xF2, 0xEF, 0xE6),
                thumb: c(0xFB, 0xF9, 0xF3),
                hover: c(0xE5, 0xE0, 0xD3),
                hairline: c(0xDC, 0xD6, 0xC7),
                text: c(0x1F, 0x21, 0x28),
                muted: c(0x5E, 0x5A, 0x50),
                faint: c(0x7C, 0x76, 0x68),
                error: c(0xA9, 0x2A, 0x1E),
                error_soft: c(0xF7, 0xE7, 0xE2),
                ok: c(0x2B, 0x6B, 0x5B),
                warn: c(0x8A, 0x5F, 0x14),
                syn_string: c(0x2C, 0x6C, 0x5E),
                syn_number: c(0x8A, 0x5F, 0x14),
                syn_builtin: c(0x3B, 0x5D, 0x84),
                shadow: Color32::from_black_alpha(28),
            },
            Mode::Graphite => Theme {
                mode,
                accent,
                accent_text: c(0x12, 0x14, 0x17),
                bg: c(0x0F, 0x11, 0x15),
                panel: c(0x17, 0x1A, 0x1F),
                raised: c(0x20, 0x24, 0x2B),
                thumb: c(0x27, 0x2C, 0x34),
                hover: c(0x2A, 0x2F, 0x37),
                hairline: c(0x2B, 0x30, 0x38),
                text: c(0xE9, 0xE6, 0xDC),
                muted: c(0xA5, 0xA1, 0x96),
                faint: c(0x76, 0x7B, 0x6F),
                error: c(0xE5, 0x64, 0x4E),
                error_soft: c(0x35, 0x1C, 0x1A),
                ok: c(0x5B, 0xB8, 0x9D),
                warn: c(0xD7, 0xA5, 0x4A),
                syn_string: c(0x6F, 0xC7, 0xA8),
                syn_number: c(0xD7, 0xA5, 0x4A),
                syn_builtin: c(0x8D, 0xB4, 0xDC),
                shadow: Color32::from_black_alpha(90),
            },
        }
    }

    /// The card surface used for tooltips, menus and popups.
    pub fn card(&self) -> Frame {
        Frame::none()
            .fill(self.panel)
            .stroke(Stroke::new(1.0_f32, self.hairline))
            .rounding(Rounding::same(RADIUS_PANE))
            .shadow(Shadow {
                offset: Vec2::new(0.0, 6.0),
                blur: 20.0,
                spread: 0.0,
                color: self.shadow,
            })
    }
}

fn base_fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "plex".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf")),
    );
    fonts.font_data.insert(
        "plex-semibold".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf")),
    );
    fonts.font_data.insert(
        "plex-mono".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf")),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "plex".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "plex-mono".to_owned());
    fonts.families.insert(
        FontFamily::Name("semibold".into()),
        vec!["plex-semibold".to_owned(), "plex".to_owned()],
    );
    fonts
}

pub fn install_fonts(ctx: &Context) {
    ctx.set_fonts(base_fonts());
}

/// Registers an imported .ttf/.otf as the editor family, falling back to Plex Mono.
pub fn install_editor_font(ctx: &Context, bytes: Vec<u8>) {
    let mut fonts = base_fonts();
    fonts
        .font_data
        .insert("editor-custom".to_owned(), FontData::from_owned(bytes));
    fonts.families.insert(
        FontFamily::Name("editor".into()),
        vec!["editor-custom".to_owned(), "plex-mono".to_owned()],
    );
    ctx.set_fonts(fonts);
}

pub fn editor_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("editor".into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

/// Linear blend, used for state colours that should arrive, not snap.
pub fn mix(from: Color32, to: Color32, t: f32) -> Color32 {
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8;
    Color32::from_rgba_unmultiplied(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
        channel(from.a(), to.a()),
    )
}

/// Section label: small, quiet, never the only thing carrying meaning.
pub fn label_font() -> FontId {
    semibold(9.5)
}

pub fn apply(ctx: &Context, theme: &Theme) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, semibold(18.0)),
        (TextStyle::Body, sans(13.0)),
        (TextStyle::Monospace, mono(12.5)),
        (TextStyle::Button, sans(12.5)),
        (TextStyle::Small, sans(10.5)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(11.0, 5.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.menu_margin = Margin::same(6.0);
    style.animation_time = 0.11;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 9.0;
    style.spacing.scroll.floating_width = 5.0;
    style.spacing.scroll.foreground_color = true;
    // A long file should show that it scrolls before the wheel is touched.
    style.spacing.scroll.dormant_handle_opacity = 0.28;

    let mut v = if theme.mode == Mode::Paper {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    v.override_text_color = Some(theme.text);
    v.panel_fill = theme.bg;
    v.window_fill = theme.panel;
    v.extreme_bg_color = theme.raised;
    v.faint_bg_color = theme.raised;
    v.window_stroke = Stroke::new(1.0_f32, theme.hairline);
    v.window_rounding = Rounding::same(RADIUS_PANE);
    v.menu_rounding = Rounding::same(RADIUS_PANE);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow {
        offset: Vec2::new(0.0, 6.0),
        blur: 20.0,
        spread: 0.0,
        color: theme.shadow,
    };
    v.selection.bg_fill = alpha(theme.accent, 48);
    v.selection.stroke = Stroke::new(1.0_f32, theme.text);
    v.hyperlink_color = theme.accent;
    v.warn_fg_color = theme.warn;
    v.error_fg_color = theme.error;
    v.text_cursor.stroke = Stroke::new(1.4_f32, theme.accent);

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = theme.panel;
    w.noninteractive.weak_bg_fill = theme.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, theme.hairline);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, theme.muted);
    w.noninteractive.rounding = Rounding::same(RADIUS_CONTROL);
    w.inactive.bg_fill = theme.raised;
    w.inactive.weak_bg_fill = theme.raised;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, theme.hairline);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, theme.text);
    w.inactive.rounding = Rounding::same(RADIUS_CONTROL);
    w.hovered.bg_fill = theme.hover;
    w.hovered.weak_bg_fill = theme.hover;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, theme.muted);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, theme.text);
    w.hovered.rounding = Rounding::same(RADIUS_CONTROL);
    w.active.bg_fill = theme.raised;
    w.active.weak_bg_fill = theme.raised;
    w.active.bg_stroke = Stroke::new(1.0_f32, theme.muted);
    w.active.fg_stroke = Stroke::new(1.0_f32, theme.text);
    w.active.rounding = Rounding::same(RADIUS_CONTROL);
    w.open.bg_fill = theme.raised;
    w.open.weak_bg_fill = theme.raised;
    w.open.bg_stroke = Stroke::new(1.0_f32, theme.hairline);
    w.open.fg_stroke = Stroke::new(1.0_f32, theme.text);
    w.open.rounding = Rounding::same(RADIUS_CONTROL);

    style.visuals = v;
    ctx.set_style(style);
}
