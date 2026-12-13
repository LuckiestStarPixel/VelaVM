//! The look: an iOS 6 world of pinstriped backgrounds, glossy blue chrome, white table cells and bevelled controls.
//! One palette per mode, Inter for text, Phosphor for icons, and the radii/spacing the screens use. Everything
//! visual reads from here.
use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Painter, Rect, Stroke,
    TextStyle, Visuals, pos2,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use prismocean_model::settings::Style;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub primary: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub background: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub surface_variant: Color32,
    /// Containers, lowest to highest.
    pub container_lowest: Color32,
    pub container_low: Color32,
    pub container: Color32,
    pub container_high: Color32,
    pub container_highest: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
    pub error: Color32,
    pub error_container: Color32,
    pub on_error_container: Color32,
    /// The navigation chrome: a glossy blue bar, its text, and the hairline under it.
    pub chrome_top: Color32,
    pub chrome_bottom: Color32,
    pub on_chrome: Color32,
    /// Hairlines between cells, and the faint pinstripes of a grouped background.
    pub separator: Color32,
    pub stripe: Color32,
}

/// Shared accents.
pub const ACCENT: Color32 = Color32::from_rgb(0x53, 0xC7, 0x6B);
pub const DANGER: Color32 = Color32::from_rgb(0xCC, 0x3B, 0x30);
pub const WARNING: Color32 = Color32::from_rgb(0xF0, 0xA8, 0x2E);
pub const PAUSED: Color32 = Color32::from_rgb(0x8C, 0x94, 0x9E);
/// Overlay hues, one per subsystem (MangoHud's convention).
pub const FPS: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x6B);
pub const CPU: Color32 = Color32::from_rgb(0x6B, 0xB8, 0xFF);
pub const GPU: Color32 = Color32::from_rgb(0x7C, 0xE3, 0x8B);
pub const MEM: Color32 = Color32::from_rgb(0xD5, 0x9B, 0xFF);
pub const DISK: Color32 = Color32::from_rgb(0xFF, 0x8F, 0xA8);
pub const LABEL: Color32 = Color32::from_rgb(0xB8, 0xBC, 0xC4);

pub const DARK: Palette = Palette {
    dark: true,
    primary: Color32::from_rgb(0x4C, 0x9A, 0xF5),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(0x14, 0x35, 0x5E),
    on_primary_container: Color32::from_rgb(0xCF, 0xE3, 0xFF),
    background: Color32::from_rgb(0x1E, 0x22, 0x27),
    on_surface: Color32::from_rgb(0xEC, 0xEE, 0xF1),
    on_surface_variant: Color32::from_rgb(0xA8, 0xB0, 0xBA),
    surface_variant: Color32::from_rgb(0x2E, 0x33, 0x3A),
    container_lowest: Color32::from_rgb(0x18, 0x1B, 0x1F),
    container_low: Color32::from_rgb(0x20, 0x24, 0x29),
    container: Color32::from_rgb(0x2A, 0x2F, 0x36),
    container_high: Color32::from_rgb(0x33, 0x39, 0x41),
    container_highest: Color32::from_rgb(0x3C, 0x43, 0x4C),
    outline: Color32::from_rgb(0x5A, 0x63, 0x6E),
    outline_variant: Color32::from_rgb(0x41, 0x48, 0x52),
    error: Color32::from_rgb(0xE5, 0x54, 0x4A),
    error_container: Color32::from_rgb(0x5A, 0x1F, 0x1B),
    on_error_container: Color32::from_rgb(0xFF, 0xD9, 0xD5),
    chrome_top: Color32::from_rgb(0x3B, 0x46, 0x57),
    chrome_bottom: Color32::from_rgb(0x1E, 0x25, 0x30),
    on_chrome: Color32::WHITE,
    separator: Color32::from_rgb(0x3A, 0x41, 0x4B),
    stripe: Color32::from_rgb(0x24, 0x29, 0x2F),
};

pub const LIGHT: Palette = Palette {
    dark: false,
    primary: Color32::from_rgb(0x1B, 0x6F, 0xCB),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(0xD9, 0xE6, 0xF7),
    on_primary_container: Color32::from_rgb(0x0A, 0x2B, 0x50),
    background: Color32::from_rgb(0xC7, 0xCE, 0xD7),
    on_surface: Color32::from_rgb(0x1E, 0x22, 0x27),
    on_surface_variant: Color32::from_rgb(0x5B, 0x66, 0x72),
    surface_variant: Color32::from_rgb(0xDC, 0xE1, 0xE7),
    container_lowest: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    container_low: Color32::from_rgb(0xF6, 0xF8, 0xFA),
    container: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    container_high: Color32::from_rgb(0xF0, 0xF3, 0xF7),
    container_highest: Color32::from_rgb(0xE1, 0xE6, 0xEC),
    outline: Color32::from_rgb(0xA7, 0xAF, 0xB9),
    outline_variant: Color32::from_rgb(0xC3, 0xCA, 0xD3),
    error: Color32::from_rgb(0xCC, 0x3B, 0x30),
    error_container: Color32::from_rgb(0xFF, 0xE0, 0xDC),
    on_error_container: Color32::from_rgb(0x5A, 0x0F, 0x0A),
    chrome_top: Color32::from_rgb(0x76, 0xA8, 0xE1),
    chrome_bottom: Color32::from_rgb(0x2A, 0x63, 0xA8),
    on_chrome: Color32::WHITE,
    separator: Color32::from_rgb(0xC6, 0xCC, 0xD4),
    stripe: Color32::from_rgb(0xBB, 0xC3, 0xCD),
};

/// The dark, brushed sidebar iOS 6 gave its navigators.
pub const SIDEBAR: Palette = Palette {
    dark: true,
    primary: Color32::from_rgb(0x5E, 0xA0, 0xE8),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(0x2B, 0x49, 0x6E),
    on_primary_container: Color32::from_rgb(0xDD, 0xEB, 0xFF),
    background: Color32::from_rgb(0x22, 0x29, 0x33),
    on_surface: Color32::from_rgb(0xF2, 0xF4, 0xF7),
    on_surface_variant: Color32::from_rgb(0xB9, 0xC2, 0xCE),
    surface_variant: Color32::from_rgb(0x39, 0x44, 0x52),
    container_lowest: Color32::from_rgb(0x1A, 0x20, 0x28),
    container_low: Color32::from_rgb(0x26, 0x2E, 0x39),
    container: Color32::from_rgb(0x2E, 0x37, 0x43),
    container_high: Color32::from_rgb(0x38, 0x43, 0x51),
    container_highest: Color32::from_rgb(0x44, 0x51, 0x61),
    outline: Color32::from_rgb(0x5F, 0x6C, 0x7C),
    outline_variant: Color32::from_rgb(0x3C, 0x47, 0x55),
    error: Color32::from_rgb(0xE5, 0x54, 0x4A),
    error_container: Color32::from_rgb(0x5A, 0x1F, 0x1B),
    on_error_container: Color32::from_rgb(0xFF, 0xD9, 0xD5),
    chrome_top: Color32::from_rgb(0x4A, 0x58, 0x6B),
    chrome_bottom: Color32::from_rgb(0x24, 0x2C, 0x37),
    on_chrome: Color32::WHITE,
    separator: Color32::from_rgb(0x39, 0x43, 0x50),
    stripe: Color32::from_rgb(0x2A, 0x32, 0x3D),
};

/// iOS 7: one flat white pane, hairline separators, no gloss anywhere.
pub const FLAT_LIGHT: Palette = Palette {
    dark: false,
    primary: Color32::from_rgb(0x00, 0x7A, 0xFF),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(0xE5, 0xF1, 0xFF),
    on_primary_container: Color32::from_rgb(0x0B, 0x3F, 0x80),
    background: Color32::from_rgb(0xEF, 0xEF, 0xF4),
    on_surface: Color32::from_rgb(0x00, 0x00, 0x00),
    on_surface_variant: Color32::from_rgb(0x8E, 0x8E, 0x93),
    surface_variant: Color32::from_rgb(0xE5, 0xE5, 0xEA),
    container_lowest: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    container_low: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    container: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    container_high: Color32::from_rgb(0xF7, 0xF7, 0xF8),
    container_highest: Color32::from_rgb(0xE9, 0xE9, 0xED),
    outline: Color32::from_rgb(0xC7, 0xC7, 0xCC),
    outline_variant: Color32::from_rgb(0xD9, 0xD9, 0xDE),
    error: Color32::from_rgb(0xFF, 0x3B, 0x30),
    error_container: Color32::from_rgb(0xFF, 0xE5, 0xE3),
    on_error_container: Color32::from_rgb(0x8A, 0x15, 0x0F),
    chrome_top: Color32::from_rgb(0xF7, 0xF7, 0xF7),
    chrome_bottom: Color32::from_rgb(0xF7, 0xF7, 0xF7),
    on_chrome: Color32::from_rgb(0x00, 0x00, 0x00),
    separator: Color32::from_rgb(0xC6, 0xC6, 0xC8),
    stripe: Color32::from_rgb(0xEF, 0xEF, 0xF4),
};

/// The same pane after dark mode: true black behind #1C1C1E cells.
pub const FLAT_DARK: Palette = Palette {
    dark: true,
    primary: Color32::from_rgb(0x0A, 0x84, 0xFF),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(0x0B, 0x2A, 0x4A),
    on_primary_container: Color32::from_rgb(0xCF, 0xE3, 0xFF),
    background: Color32::from_rgb(0x00, 0x00, 0x00),
    on_surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    on_surface_variant: Color32::from_rgb(0x8E, 0x8E, 0x93),
    surface_variant: Color32::from_rgb(0x2C, 0x2C, 0x2E),
    container_lowest: Color32::from_rgb(0x00, 0x00, 0x00),
    container_low: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    container: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    container_high: Color32::from_rgb(0x2C, 0x2C, 0x2E),
    container_highest: Color32::from_rgb(0x3A, 0x3A, 0x3C),
    outline: Color32::from_rgb(0x48, 0x48, 0x4A),
    outline_variant: Color32::from_rgb(0x38, 0x38, 0x3A),
    error: Color32::from_rgb(0xFF, 0x45, 0x3A),
    error_container: Color32::from_rgb(0x4A, 0x12, 0x10),
    on_error_container: Color32::from_rgb(0xFF, 0xD9, 0xD5),
    chrome_top: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    chrome_bottom: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    on_chrome: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    separator: Color32::from_rgb(0x38, 0x38, 0x3A),
    stripe: Color32::from_rgb(0x00, 0x00, 0x00),
};

/// A flat sidebar: a light rail in light mode, near-black in dark mode.
pub const FLAT_SIDEBAR_LIGHT: Palette = Palette {
    dark: false,
    primary: Color32::from_rgb(0x00, 0x7A, 0xFF),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(0xE5, 0xF1, 0xFF),
    on_primary_container: Color32::from_rgb(0x0B, 0x3F, 0x80),
    background: Color32::from_rgb(0xF7, 0xF7, 0xF8),
    on_surface: Color32::from_rgb(0x00, 0x00, 0x00),
    on_surface_variant: Color32::from_rgb(0x8E, 0x8E, 0x93),
    surface_variant: Color32::from_rgb(0xE5, 0xE5, 0xEA),
    container_lowest: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    container_low: Color32::from_rgb(0xF7, 0xF7, 0xF8),
    container: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    container_high: Color32::from_rgb(0xEF, 0xEF, 0xF4),
    container_highest: Color32::from_rgb(0xE5, 0xE5, 0xEA),
    outline: Color32::from_rgb(0xC7, 0xC7, 0xCC),
    outline_variant: Color32::from_rgb(0xD9, 0xD9, 0xDE),
    error: Color32::from_rgb(0xFF, 0x3B, 0x30),
    error_container: Color32::from_rgb(0xFF, 0xE5, 0xE3),
    on_error_container: Color32::from_rgb(0x8A, 0x15, 0x0F),
    chrome_top: Color32::from_rgb(0xF7, 0xF7, 0xF7),
    chrome_bottom: Color32::from_rgb(0xF7, 0xF7, 0xF7),
    on_chrome: Color32::from_rgb(0x00, 0x00, 0x00),
    separator: Color32::from_rgb(0xC6, 0xC6, 0xC8),
    stripe: Color32::from_rgb(0xF7, 0xF7, 0xF8),
};

pub const FLAT_SIDEBAR_DARK: Palette = Palette {
    dark: true,
    primary: Color32::from_rgb(0x0A, 0x84, 0xFF),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(0x0B, 0x2A, 0x4A),
    on_primary_container: Color32::from_rgb(0xCF, 0xE3, 0xFF),
    background: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    on_surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    on_surface_variant: Color32::from_rgb(0x8E, 0x8E, 0x93),
    surface_variant: Color32::from_rgb(0x2C, 0x2C, 0x2E),
    container_lowest: Color32::from_rgb(0x00, 0x00, 0x00),
    container_low: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    container: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    container_high: Color32::from_rgb(0x2C, 0x2C, 0x2E),
    container_highest: Color32::from_rgb(0x3A, 0x3A, 0x3C),
    outline: Color32::from_rgb(0x48, 0x48, 0x4A),
    outline_variant: Color32::from_rgb(0x38, 0x38, 0x3A),
    error: Color32::from_rgb(0xFF, 0x45, 0x3A),
    error_container: Color32::from_rgb(0x4A, 0x12, 0x10),
    on_error_container: Color32::from_rgb(0xFF, 0xD9, 0xD5),
    chrome_top: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    chrome_bottom: Color32::from_rgb(0x1C, 0x1C, 0x1E),
    on_chrome: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    separator: Color32::from_rgb(0x38, 0x38, 0x3A),
    stripe: Color32::from_rgb(0x1C, 0x1C, 0x1E),
};

static STYLE: AtomicU8 = AtomicU8::new(0);

/// Tell the drawing code which world it is in; every widget asks `is_flat()`.
pub fn set_style(style: Style) {
    STYLE.store(match style {
        Style::Skeuomorphic => 0,
        Style::Flat => 1,
    }, Ordering::Relaxed);
}

pub fn is_flat() -> bool {
    STYLE.load(Ordering::Relaxed) == 1
}

/// The palette for the chosen world and light/dark mode.
pub fn palette(style: Style, dark: bool) -> Palette {
    match (style, dark) {
        (Style::Flat, true) => FLAT_DARK,
        (Style::Flat, false) => FLAT_LIGHT,
        (Style::Skeuomorphic, true) => DARK,
        (Style::Skeuomorphic, false) => LIGHT,
    }
}

pub fn sidebar(dark: bool) -> Palette {
    if is_flat() {
        if dark { FLAT_SIDEBAR_DARK } else { FLAT_SIDEBAR_LIGHT }
    } else {
        SIDEBAR
    }
}

/// Corner radii: iOS 6 rounded its cells at 10, its buttons at 8.
pub mod radius {
    pub const SMALL: u8 = 8;
    pub const ROW: u8 = 10;
    pub const CARD: u8 = 10;
    pub const DOCK: u8 = 10;
    pub const PILL: u8 = 15;
    /// iOS 7's rounded rectangles: controls at 7, panes at 10.
    pub const FLAT_CONTROL: u8 = 7;
    pub const FLAT_ROW: u8 = 10;
}

/// Font families beyond egui's two built-ins.
pub fn medium() -> FontFamily {
    FontFamily::Name("medium".into())
}
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}
pub fn icons() -> FontFamily {
    FontFamily::Name("icons".into())
}
pub fn icons_fill() -> FontFamily {
    FontFamily::Name("icons-fill".into())
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add("inter", include_bytes!("../../assets/fonts/Inter-Regular.ttf"));
    add("inter-medium", include_bytes!("../../assets/fonts/Inter-Medium.ttf"));
    add("inter-semibold", include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"));
    add("phosphor", include_bytes!("../../assets/fonts/Phosphor.ttf"));
    add("phosphor-fill", include_bytes!("../../assets/fonts/Phosphor-Fill.ttf"));
    let fallback: Vec<String> = fonts.families[&FontFamily::Proportional].clone();
    let family = |primary: &str| -> Vec<String> {
        let mut list = vec![primary.to_string()];
        list.extend(fallback.iter().cloned());
        list
    };
    fonts.families.insert(FontFamily::Proportional, family("inter"));
    fonts.families.insert(medium(), family("inter-medium"));
    fonts.families.insert(semibold(), family("inter-semibold"));
    fonts.families.insert(icons(), vec!["phosphor".into()]);
    fonts.families.insert(icons_fill(), vec!["phosphor-fill".into()]);
    ctx.set_fonts(fonts);
}

/// Fonts used across screens beyond egui's built-in text styles.
pub fn title() -> FontId {
    FontId::new(16.0, semibold())
}
pub fn headline() -> FontId {
    FontId::new(22.0, semibold())
}
/// The bold white title in a navigation bar.
pub fn chrome_title() -> FontId {
    FontId::new(17.0, semibold())
}
pub fn label() -> FontId {
    FontId::new(12.0, medium())
}

pub fn apply(ctx: &egui::Context, palette: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    style.text_styles = [
        (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(14.0, medium())),
        (TextStyle::Heading, FontId::new(20.0, semibold())),
        (TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(16.0, 8.0);
    style.spacing.interact_size.y = 36.0;
    style.spacing.window_margin = Margin::same(20);
    style.spacing.menu_margin = Margin::same(6);
    style.spacing.scroll.floating = true;
    style.interaction.selectable_labels = false;

    let mut v = if palette.dark { Visuals::dark() } else { Visuals::light() };
    v.override_text_color = Some(palette.on_surface);
    v.panel_fill = palette.background;
    v.window_fill = palette.container;
    v.window_stroke = Stroke::new(1.0, palette.outline);
    v.window_corner_radius = CornerRadius::same(radius::CARD);
    v.menu_corner_radius = CornerRadius::same(radius::ROW);
    v.extreme_bg_color = palette.container_highest;
    v.faint_bg_color = palette.container_low;
    v.code_bg_color = palette.container_high;
    v.hyperlink_color = palette.primary;
    v.selection.bg_fill = palette.primary.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, palette.primary);
    v.window_shadow =
        egui::epaint::Shadow { offset: [0, 6], blur: 16, spread: 0, color: Color32::from_black_alpha(80) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 5], blur: 14, spread: 0, color: Color32::from_black_alpha(60) };
    v.slider_trailing_fill = true;

    let corner = CornerRadius::same(radius::SMALL);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = palette.container;
    w.noninteractive.weak_bg_fill = palette.container;
    w.noninteractive.bg_stroke = Stroke::new(1.0, palette.outline_variant);
    w.noninteractive.fg_stroke = Stroke::new(1.0, palette.on_surface);
    w.noninteractive.corner_radius = corner;
    for (state, fill) in [
        (&mut w.inactive, palette.container_highest),
        (&mut w.hovered, palette.surface_variant),
        (&mut w.active, palette.outline_variant),
        (&mut w.open, palette.container_highest),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        // As wide as the hover outline, but unseen: egui narrows a button's padding by its outline's width, so a
        // button with an outline of its own (a menu chip, a key cap) would otherwise shift its label on hover.
        state.bg_stroke = Stroke::new(1.0, Color32::TRANSPARENT);
        state.fg_stroke = Stroke::new(1.5, palette.on_surface);
        state.corner_radius = corner;
        state.expansion = 0.0;
    }
    w.hovered.bg_stroke = Stroke::new(1.0, palette.outline);
    style.visuals = v;
    // The palette already follows the system theme when asked to; give egui's dark and light slots the same style.
    ctx.set_theme(if palette.dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
}

/// Mix towards white (`t > 0`) or black (`t < 0`).
pub fn shade(color: Color32, t: f32) -> Color32 {
    let target = if t >= 0.0 { Color32::WHITE } else { Color32::BLACK };
    let t = t.abs().clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgb(
        mix(color.r(), target.r()),
        mix(color.g(), target.g()),
        mix(color.b(), target.b()),
    )
}

/// How far a rounded corner cuts into a row that sits `d` pixels from the edge.
fn corner_inset(radius: u8, d: f32) -> f32 {
    let r = radius as f32;
    if d >= r || r <= 0.0 {
        return 0.0;
    }
    let dy = r - d;
    r - (r * r - dy * dy).max(0.0).sqrt()
}

/// A vertical shade drawn as one mesh: rows inset to the corner circles, triangles between them, so no seam or stripe
/// can show and the silhouette follows the rounding.
fn shade_mesh(painter: &Painter, rect: Rect, corner: CornerRadius, colour_at: impl Fn(f32) -> Color32) {
    use eframe::egui::epaint::{Mesh, Vertex, WHITE_UV};
    let height = rect.height().max(1.0);
    let step = 2.0;
    let rows = (height / step).ceil().max(1.0) as i32 + 1;
    let mut mesh = Mesh::default();
    for i in 0..rows {
        let d = (i as f32 * step).min(height);
        let y = rect.top() + d;
        let from_bottom = height - d;
        let left = corner_inset(corner.nw, d).max(corner_inset(corner.sw, from_bottom));
        let right = corner_inset(corner.ne, d).max(corner_inset(corner.se, from_bottom));
        let colour = colour_at((d / height).clamp(0.0, 1.0));
        mesh.vertices.push(Vertex { pos: pos2(rect.left() + left, y), uv: WHITE_UV, color: colour });
        mesh.vertices.push(Vertex { pos: pos2(rect.right() - right, y), uv: WHITE_UV, color: colour });
        if i > 0 {
            let base = 2 * i as u32;
            mesh.indices.extend_from_slice(&[base - 2, base - 1, base, base - 1, base + 1, base]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// A vertical gradient that keeps the rounded corners.
pub fn gradient(painter: &Painter, rect: Rect, corner: CornerRadius, top: Color32, bottom: Color32) {
    // Small controls get one flat fill in the middle of the range: at their size the gradient is invisible, and the mesh
    // behind it would need antialiasing it does not have. Larger surfaces (bars, the sidebar) get the real gradient.
    if rect.height() <= 46.0 {
        painter.rect_filled(rect, corner, lerp_color(top, bottom, 0.42));
        return;
    }
    painter.rect_filled(rect, corner, lerp_color(top, bottom, 0.5));
    shade_mesh(painter, rect, corner, |t| lerp_color(top, bottom, t));
}

/// A vertical gradient whatever the height: the navigation bar is short but still needs one.
pub fn gradient_smooth(painter: &Painter, rect: Rect, corner: CornerRadius, top: Color32, bottom: Color32) {
    painter.rect_filled(rect, corner, lerp_color(top, bottom, 0.5));
    shade_mesh(painter, rect, corner, |t| lerp_color(top, bottom, t));
}

/// Mix two colours, 0 → `a`, 1 → `b`.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    lerp_color(a, b, t)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// The glossy highlight iOS 6 gave a control: white along the top edge, fading out over the upper half with no hard
/// edge of its own.
pub fn gloss(painter: &Painter, rect: Rect, corner: CornerRadius, alpha: u8) {
    if alpha == 0 || rect.height() < 4.0 {
        return;
    }
    let fade = 0.55;
    shade_mesh(painter, rect, corner, |t| {
        let u = (t / fade).min(1.0);
        Color32::from_white_alpha((alpha as f32 * (1.0 - u).powf(1.5)).round() as u8)
    });
}

/// The shadow under a raised control. iOS 6 dropped it below the shape only, so this stays off the sides and top: two
/// faint rounded layers just under the bottom edge, never a ring around the control.
pub fn drop_shadow(_painter: &Painter, _rect: Rect, _corner: CornerRadius, _alpha: u8) {
    // No shadows in the skeuomorphic style: at this size they read as a second, misplaced edge rather than depth.
}

/// A bevelled control face: gradient fill, gloss, an inner light rim at the top, an inner shade at the bottom and a dark
/// hairline all round.
pub fn bevel(painter: &Painter, rect: Rect, corner: CornerRadius, top: Color32, bottom: Color32, border: Color32) {
    gradient(painter, rect, corner, top, bottom);
    gloss(painter, rect, corner, 60);
    let inset = (corner.nw.min(corner.ne) / 2).max(3) as f32;
    painter.hline(
        rect.left() + inset..=rect.right() - inset,
        rect.top() + 1.0,
        Stroke::new(1.0, Color32::from_white_alpha(110)),
    );
    painter.hline(
        rect.left() + inset..=rect.right() - inset,
        rect.bottom() - 1.0,
        Stroke::new(1.0, Color32::from_black_alpha(46)),
    );
    painter.rect_stroke(rect, corner, Stroke::new(1.25, border), egui::StrokeKind::Inside);
}

/// Faint horizontal pinstripes, iOS 6's grouped-table background.
pub fn pinstripes(painter: &Painter, rect: Rect, stripe: Color32, background: Color32) {
    painter.rect_filled(rect, CornerRadius::ZERO, background);
    let step = 4.0;
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.hline(rect.left()..=rect.right(), y, Stroke::new(1.0, stripe.gamma_multiply(0.3)));
        y += step;
    }
}
