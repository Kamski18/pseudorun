//! Visual language: warm drafting paper and graphite, IBM Plex type.

use egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Rounding, Shadow, Stroke,
    TextStyle, Vec2, Visuals,
};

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
    pub bg: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub hairline: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub error: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub syn_string: Color32,
    pub syn_number: Color32,
    pub syn_builtin: Color32,
}

impl Theme {
    pub fn new(mode: Mode, accent: Accent) -> Theme {
        let accent = accent.color(mode);
        match mode {
            Mode::Paper => Theme {
                mode,
                accent,
                accent_text: c(0xFF, 0xFA, 0xF2),
                bg: c(0xEF, 0xEC, 0xE4),
                panel: c(0xFA, 0xF8, 0xF2),
                raised: c(0xF1, 0xED, 0xE4),
                hover: c(0xE8, 0xE3, 0xD7),
                hairline: c(0xDD, 0xD7, 0xC8),
                text: c(0x24, 0x26, 0x2A),
                muted: c(0x6C, 0x68, 0x5D),
                faint: c(0x9B, 0x96, 0x87),
                error: c(0xA9, 0x2A, 0x20),
                ok: c(0x2C, 0x6C, 0x5E),
                warn: c(0x8F, 0x65, 0x1F),
                syn_string: c(0x2C, 0x6C, 0x5E),
                syn_number: c(0x8F, 0x65, 0x1F),
                syn_builtin: c(0x3F, 0x61, 0x88),
            },
            Mode::Graphite => Theme {
                mode,
                accent,
                accent_text: c(0x12, 0x14, 0x17),
                bg: c(0x12, 0x14, 0x18),
                panel: c(0x19, 0x1C, 0x21),
                raised: c(0x22, 0x26, 0x2C),
                hover: c(0x2B, 0x30, 0x37),
                hairline: c(0x2A, 0x2F, 0x36),
                text: c(0xE9, 0xE6, 0xDC),
                muted: c(0x9A, 0x97, 0x8C),
                faint: c(0x6E, 0x73, 0x68),
                error: c(0xE5, 0x64, 0x4E),
                ok: c(0x5B, 0xB8, 0x9D),
                warn: c(0xD7, 0xA5, 0x4A),
                syn_string: c(0x6F, 0xC7, 0xA8),
                syn_number: c(0xD7, 0xA5, 0x4A),
                syn_builtin: c(0x8D, 0xB4, 0xDC),
            },
        }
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

pub fn apply(ctx: &Context, theme: &Theme) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, semibold(20.0)),
        (TextStyle::Body, sans(13.5)),
        (TextStyle::Monospace, mono(12.5)),
        (TextStyle::Button, sans(13.0)),
        (TextStyle::Small, sans(11.0)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    style.spacing.interact_size.y = 28.0;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;
    style.animation_time = 0.12;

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
    v.window_rounding = Rounding::same(10.0);
    v.menu_rounding = Rounding::same(8.0);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow {
        offset: Vec2::new(0.0, 4.0),
        blur: 18.0,
        spread: 0.0,
        color: Color32::from_black_alpha(50),
    };
    v.selection.bg_fill = alpha(theme.accent, 60);
    v.selection.stroke = Stroke::new(1.0_f32, theme.text);
    v.hyperlink_color = theme.accent;
    v.warn_fg_color = theme.warn;
    v.error_fg_color = theme.error;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = theme.panel;
    w.noninteractive.weak_bg_fill = theme.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, theme.hairline);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, theme.muted);
    w.noninteractive.rounding = Rounding::same(6.0);
    w.inactive.bg_fill = theme.raised;
    w.inactive.weak_bg_fill = theme.raised;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, theme.hairline);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, theme.text);
    w.inactive.rounding = Rounding::same(6.0);
    w.hovered.bg_fill = theme.hover;
    w.hovered.weak_bg_fill = theme.hover;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, theme.muted);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, theme.text);
    w.hovered.rounding = Rounding::same(6.0);
    w.active.bg_fill = theme.accent;
    w.active.weak_bg_fill = theme.accent;
    w.active.bg_stroke = Stroke::new(1.0_f32, theme.accent);
    w.active.fg_stroke = Stroke::new(1.0_f32, theme.accent_text);
    w.active.rounding = Rounding::same(6.0);
    w.open.bg_fill = theme.raised;
    w.open.weak_bg_fill = theme.raised;
    w.open.bg_stroke = Stroke::new(1.0_f32, theme.hairline);
    w.open.fg_stroke = Stroke::new(1.0_f32, theme.text);
    w.open.rounding = Rounding::same(6.0);

    style.visuals = v;
    ctx.set_style(style);
}
