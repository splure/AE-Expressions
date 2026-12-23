//! Every colour, size and font used by the app.

use std::sync::Arc;

use eframe::egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Stroke, ThemePreference,
};

pub const BG: Color32 = Color32::from_rgb(23, 24, 31);
pub const CARD: Color32 = Color32::from_rgb(32, 34, 44);
pub const POPUP: Color32 = Color32::from_rgb(40, 42, 54);
pub const ACCENT: Color32 = Color32::from_rgb(0x7F, 0xC8, 0xFF);
/// After Effects' own colours, used by the app icon.
pub const LOGO_TILE: Color32 = Color32::from_rgb(0x00, 0x00, 0x5B);
pub const LOGO_MARK: Color32 = Color32::from_rgb(0x99, 0x99, 0xFF);
pub const TEXT: Color32 = Color32::from_rgb(236, 237, 243);
pub const MUTED: Color32 = Color32::from_rgb(166, 169, 184);
pub const CLOSE: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);
pub const SNOW: Color32 = Color32::from_rgb(0xEE, 0xF3, 0xF8);

/// The emoji and colour that mark a section everywhere it shows up.
#[derive(Clone, Copy)]
pub struct Look {
    pub emoji: &'static str,
    pub color: Color32,
}

const fn look(emoji: &'static str, r: u8, g: u8, b: u8) -> Look {
    Look {
        emoji,
        color: Color32::from_rgb(r, g, b),
    }
}

pub const ALL: Look = Look {
    emoji: "🎬",
    color: ACCENT,
};

/// In the same order as the sections in `expressions.md`.
const SECTIONS: [Look; 9] = [
    look("🏀", 0xFF, 0xA0, 0x5C),
    look("🎈", 0xFF, 0x86, 0x86),
    look("🚀", 0x5F, 0xE0, 0xCF),
    look("🔁", 0x7F, 0xE3, 0x95),
    look("👻", 0xB9, 0xA8, 0xFF),
    look("💬", 0xFF, 0xD6, 0x66),
    look("🔗", 0x74, 0xB4, 0xFF),
    look("✨", 0xFF, 0x92, 0xCB),
    look("💡", 0xF2, 0xE2, 0x94),
];

/// Sections added past the end of the list get the All look.
pub fn section(index: usize) -> Look {
    SECTIONS.get(index).copied().unwrap_or(ALL)
}

pub const RADIUS: u8 = 10;
pub const FIELD_RADIUS: u8 = 8;
pub const TITLEBAR_HEIGHT: f32 = 48.0;
pub const NAV_WIDTH: f32 = 212.0;
pub const CONTENT_WIDTH: f32 = 760.0;

const MEDIUM: &str = "medium";
const EMOJI: &str = "emoji";

pub fn body() -> FontId {
    FontId::proportional(14.0)
}

pub fn small() -> FontId {
    FontId::proportional(12.0)
}

pub fn title() -> FontId {
    FontId::new(34.0, FontFamily::Name(MEDIUM.into()))
}

pub fn heading() -> FontId {
    FontId::new(17.0, FontFamily::Name(MEDIUM.into()))
}

pub fn strong() -> FontId {
    FontId::new(14.0, FontFamily::Name(MEDIUM.into()))
}

pub fn nav() -> FontId {
    FontId::proportional(15.0)
}

pub fn link() -> FontId {
    FontId::proportional(13.0)
}

pub fn code() -> FontId {
    FontId::monospace(13.0)
}

pub fn badge() -> FontId {
    FontId::new(12.0, FontFamily::Name(MEDIUM.into()))
}

pub fn emoji(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(EMOJI.into()))
}

/// White at `alpha`, for fills and hairlines on top of the background.
pub fn white(alpha: f32) -> Color32 {
    Color32::from_white_alpha(alpha.round() as u8)
}

/// Returns whether a colour emoji font was found.
pub fn apply(ctx: &Context) -> bool {
    let mut fonts = FontDefinitions::empty();
    let sources: [(&str, &'static [u8], FontFamily); 3] = [
        (
            "geist",
            include_bytes!("../assets/Geist-Regular.ttf"),
            FontFamily::Proportional,
        ),
        (
            "geist-medium",
            include_bytes!("../assets/Geist-Medium.ttf"),
            FontFamily::Name(MEDIUM.into()),
        ),
        (
            "jetbrains-mono",
            include_bytes!("../assets/JetBrainsMono-Regular.ttf"),
            FontFamily::Monospace,
        ),
    ];
    for (name, bytes, family) in sources {
        fonts
            .font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
        fonts.families.insert(family, vec![name.into()]);
    }
    let emoji = [
        r"C:\Windows\Fonts\seguiemj.ttf",
        "/System/Library/Fonts/Apple Color Emoji.ttc",
        "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
        "/usr/share/fonts/noto/NotoColorEmoji.ttf",
    ]
    .iter()
    .find_map(|path| std::fs::read(path).ok());
    let found = emoji.is_some();
    if let Some(bytes) = emoji {
        fonts
            .font_data
            .insert(EMOJI.into(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .insert(FontFamily::Name(EMOJI.into()), vec![EMOJI.into()]);
    }
    ctx.set_fonts(fonts);

    ctx.set_theme(ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        let v = &mut style.visuals;
        v.panel_fill = BG;
        v.window_fill = BG;
        v.extreme_bg_color = BG;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT.gamma_multiply(0.3);
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        style.spacing.item_spacing.y = 0.0;
        style.spacing.scroll.bar_width = 6.0;
    });
    found
}
