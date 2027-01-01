//! Visual language for Planme: an editorial, warm-paper workspace with a deep
//! forest-green frame and fresh green growth accents.

use eframe::egui::{
    self, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, Style,
    Visuals,
};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Core page palette
// ---------------------------------------------------------------------------

pub const BG: Color32 = Color32::from_rgb(0xF4, 0xF0, 0xE7);
pub const BG_DEEP: Color32 = Color32::from_rgb(0xEC, 0xE6, 0xDA);
pub const CARD: Color32 = Color32::from_rgb(0xFF, 0xFC, 0xF6);
pub const CARD_BRIGHT: Color32 = Color32::from_rgb(0xFF, 0xFE, 0xFB);
pub const CARD_SOFT: Color32 = Color32::from_rgb(0xF9, 0xF5, 0xED);
pub const CARD_HOVER: Color32 = Color32::from_rgb(0xF6, 0xF1, 0xE7);
pub const NOTE_BG: Color32 = Color32::from_rgb(0xFF, 0xF9, 0xED);

pub const INK: Color32 = Color32::from_rgb(0x1B, 0x26, 0x21);
pub const INK_SOFT: Color32 = Color32::from_rgb(0x41, 0x4E, 0x47);
pub const MUTED: Color32 = Color32::from_rgb(0x73, 0x7A, 0x71);
pub const FAINT: Color32 = Color32::from_rgb(0x9B, 0xA0, 0x96);
pub const BORDER: Color32 = Color32::from_rgb(0xE6, 0xDF, 0xD2);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0xD8, 0xD0, 0xC0);
pub const DIVIDER: Color32 = Color32::from_rgb(0xEE, 0xE8, 0xDC);

// ---------------------------------------------------------------------------
// Sidebar & hero (deep forest surfaces)
// ---------------------------------------------------------------------------

pub const SIDEBAR: Color32 = Color32::from_rgb(0x13, 0x24, 0x1D);
pub const SIDEBAR_2: Color32 = Color32::from_rgb(0x1B, 0x33, 0x29);
pub const SIDEBAR_3: Color32 = Color32::from_rgb(0x25, 0x45, 0x38);
pub const SIDEBAR_LINE: Color32 = Color32::from_rgb(0x2A, 0x45, 0x39);
pub const SIDEBAR_TEXT: Color32 = Color32::from_rgb(0xF7, 0xF2, 0xE6);
pub const SIDEBAR_MUTED: Color32 = Color32::from_rgb(0x9D, 0xB3, 0xA7);
pub const SIDEBAR_FAINT: Color32 = Color32::from_rgb(0x6F, 0x8A, 0x7D);

pub const HERO_BG: Color32 = Color32::from_rgb(0x14, 0x27, 0x1F);
pub const HERO_PANEL: Color32 = Color32::from_rgb(0x1B, 0x36, 0x2B);
pub const HERO_PANEL_LINE: Color32 = Color32::from_rgb(0x2C, 0x4C, 0x3E);
pub const HERO_TEXT: Color32 = Color32::from_rgb(0xF9, 0xF5, 0xE9);
pub const HERO_MUTED: Color32 = Color32::from_rgb(0x9B, 0xB4, 0xA7);
pub const HERO_EMPTY: Color32 = Color32::from_rgb(0x22, 0x3B, 0x30);
pub const HERO_FUTURE: Color32 = Color32::from_rgb(0x1A, 0x30, 0x27);
pub const HERO_MISSED: Color32 = Color32::from_rgb(0x51, 0x3F, 0x30);

// ---------------------------------------------------------------------------
// Accents
// ---------------------------------------------------------------------------

pub const GREEN: Color32 = Color32::from_rgb(0x24, 0x8F, 0x5C);
pub const GREEN_HOVER: Color32 = Color32::from_rgb(0x2B, 0xA5, 0x6B);
pub const GREEN_DARK: Color32 = Color32::from_rgb(0x16, 0x62, 0x40);
pub const GREEN_BRIGHT: Color32 = Color32::from_rgb(0x4C, 0xD1, 0x8A);
pub const GREEN_GLOW: Color32 = Color32::from_rgb(0x7C, 0xEB, 0xAB);
pub const LIME: Color32 = Color32::from_rgb(0xB9, 0xE8, 0xA6);
pub const LIME_SOFT: Color32 = Color32::from_rgb(0xE4, 0xF3, 0xD7);
pub const GREEN_SOFT: Color32 = Color32::from_rgb(0xE2, 0xF1, 0xE5);
pub const GREEN_SOFT_HOVER: Color32 = Color32::from_rgb(0xD2, 0xE9, 0xD8);

pub const AMBER: Color32 = Color32::from_rgb(0xE0, 0x9E, 0x48);
pub const AMBER_BRIGHT: Color32 = Color32::from_rgb(0xF2, 0xC4, 0x6E);
pub const AMBER_SOFT: Color32 = Color32::from_rgb(0xFB, 0xF0, 0xDB);
pub const AMBER_INK: Color32 = Color32::from_rgb(0x8D, 0x5D, 0x18);

pub const CLAY: Color32 = Color32::from_rgb(0xD0, 0x76, 0x50);
pub const CLAY_SOFT: Color32 = Color32::from_rgb(0xFA, 0xE9, 0xE1);
pub const CLAY_INK: Color32 = Color32::from_rgb(0xA5, 0x4A, 0x2B);

pub const BLUE: Color32 = Color32::from_rgb(0x3E, 0x74, 0xAE);
pub const BLUE_SOFT: Color32 = Color32::from_rgb(0xE4, 0xEE, 0xF8);
pub const BLUE_INK: Color32 = Color32::from_rgb(0x2C, 0x5B, 0x8C);

pub const VIOLET: Color32 = Color32::from_rgb(0x76, 0x5C, 0xB4);
pub const VIOLET_SOFT: Color32 = Color32::from_rgb(0xED, 0xE8, 0xF8);
pub const VIOLET_INK: Color32 = Color32::from_rgb(0x56, 0x40, 0x8C);

pub const RED: Color32 = Color32::from_rgb(0xC2, 0x53, 0x43);
pub const RED_SOFT: Color32 = Color32::from_rgb(0xFA, 0xE8, 0xE3);

// Code editor palette
pub const CODE_BG: Color32 = Color32::from_rgb(0x0F, 0x1C, 0x17);
pub const CODE_PANEL: Color32 = Color32::from_rgb(0x12, 0x23, 0x1C);
pub const CODE_LINE: Color32 = Color32::from_rgb(0x20, 0x3A, 0x2F);
pub const CODE_TEXT: Color32 = Color32::from_rgb(0xDD, 0xE8, 0xE0);
pub const CODE_MUTED: Color32 = Color32::from_rgb(0x6C, 0x88, 0x7A);

// ---------------------------------------------------------------------------
// Shared elevation
// ---------------------------------------------------------------------------

pub fn card_shadow() -> Shadow {
    Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0x3A, 0x2F, 0x1C, 22),
    }
}

pub fn soft_shadow() -> Shadow {
    Shadow {
        offset: [0, 3],
        blur: 12,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0x2A, 0x22, 0x14, 18),
    }
}

pub fn popup_shadow() -> Shadow {
    Shadow {
        offset: [0, 16],
        blur: 48,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0x1A, 0x16, 0x0E, 55),
    }
}

// ---------------------------------------------------------------------------
// Color utilities
// ---------------------------------------------------------------------------

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    let alpha = lerp(a.a(), b.a());
    Color32::from_rgba_unmultiplied(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()), alpha)
}

pub fn alpha(color: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub fn white_alpha(a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub fn black_alpha(a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(0, 0, 0, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

// ---------------------------------------------------------------------------
// Fonts
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
    ExtraBold,
}

fn family(name: &'static str) -> FontFamily {
    FontFamily::Name(name.into())
}

/// UI sans font (Manrope) at a given weight.
pub fn font(size: f32, weight: Weight) -> FontId {
    let name = match weight {
        Weight::Regular => "manrope",
        Weight::Medium => "manrope_medium",
        Weight::SemiBold => "manrope_semibold",
        Weight::Bold => "manrope_bold",
        Weight::ExtraBold => "manrope_extrabold",
    };
    FontId::new(size, family(name))
}

/// Editorial display serif (Instrument Serif).
pub fn display(size: f32) -> FontId {
    FontId::new(size, family("display"))
}

pub fn display_italic(size: f32) -> FontId {
    FontId::new(size, family("display_italic"))
}

/// Monospace (JetBrains Mono).
pub fn mono(size: f32) -> FontId {
    FontId::new(size, family("mono"))
}

pub fn mono_bold(size: f32) -> FontId {
    FontId::new(size, family("mono_bold"))
}

pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };

    add("manrope", include_bytes!("../assets/fonts/Manrope-Regular.ttf"));
    add("manrope_medium", include_bytes!("../assets/fonts/Manrope-Medium.ttf"));
    add("manrope_semibold", include_bytes!("../assets/fonts/Manrope-SemiBold.ttf"));
    add("manrope_bold", include_bytes!("../assets/fonts/Manrope-Bold.ttf"));
    add("manrope_extrabold", include_bytes!("../assets/fonts/Manrope-ExtraBold.ttf"));
    add("display", include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"));
    add("display_italic", include_bytes!("../assets/fonts/InstrumentSerif-Italic.ttf"));
    add("mono", include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"));
    add("mono_bold", include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf"));

    let fallbacks = vec!["emoji-icon-font".to_owned(), "NotoEmoji-Regular".to_owned()];

    let with_fallback = |mut list: Vec<String>| -> Vec<String> {
        for f in &fallbacks {
            if fonts.font_data.contains_key(f) && !list.contains(f) {
                list.push(f.clone());
            }
        }
        list
    };

    fonts.families.insert(FontFamily::Proportional, with_fallback(vec!["manrope".into()]));
    fonts.families.insert(FontFamily::Monospace, with_fallback(vec!["mono".into()]));

    for (fam, font) in [
        ("manrope", "manrope"),
        ("manrope_medium", "manrope_medium"),
        ("manrope_semibold", "manrope_semibold"),
        ("manrope_bold", "manrope_bold"),
        ("manrope_extrabold", "manrope_extrabold"),
        ("display", "display"),
        ("display_italic", "display_italic"),
        ("mono", "mono"),
        ("mono_bold", "mono_bold"),
    ] {
        fonts.families.insert(
            family(fam),
            with_fallback(vec![
                font.into(),
                "manrope".into(),
                "display".into(),
            ]),
        );
    }

    // Make display/serif families fall back to their sibling for italics etc.
    fonts.families.insert(family("display"), with_fallback(vec!["display".into(), "manrope".into()]));
    fonts.families.insert(family("display_italic"), with_fallback(vec!["display_italic".into(), "display".into(), "manrope".into()]));

    ctx.set_fonts(fonts);
}

/// Install a minimal, calm egui style. Most surfaces are custom painted, but
/// stock widgets (text edits, scroll areas, tooltips) inherit these settings.
pub fn install_style(ctx: &Context) {
    let mut style = Style::default();
    style.visuals = Visuals::light();
    style.visuals.override_text_color = Some(INK);
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = CARD;
    style.visuals.window_stroke = Stroke::new(1.0, BORDER);
    style.visuals.extreme_bg_color = CARD_SOFT;
    style.visuals.faint_bg_color = CARD_SOFT;
    style.visuals.code_bg_color = Color32::from_rgb(0xF0, 0xEB, 0xE1);
    style.visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x4C, 0xD1, 0x8A, 70);
    style.visuals.selection.stroke = Stroke::new(1.0, GREEN_DARK);
    style.visuals.hyperlink_color = BLUE_INK;
    style.visuals.text_cursor.stroke = Stroke::new(1.6, INK);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    style.visuals.widgets.active.bg_stroke = Stroke::NONE;

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.floating_allocated_width = 0.0;
    style.spacing.interact_size.y = 32.0;

    ctx.set_style(style);
}
