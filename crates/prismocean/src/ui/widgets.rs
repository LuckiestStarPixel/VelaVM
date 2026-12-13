//! The app's reusable controls, painted the iOS 6 way: bevelled faces, a glossy top half, a dark hairline.
//! Buttons size to their label (never full width).
use super::i18n::tr;
use super::theme::{self, Palette, radius};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Response, RichText, Sense, Stroke, Ui, Vec2, vec2,
};

pub fn icon_text(icon: &str, size: f32) -> RichText {
    RichText::new(icon).family(theme::icons()).size(size)
}

/// An icon on its own: a tinted glyph when the style is flat, and in the skeuomorphic style the glossy rounded
/// square iOS 6 puts next to a setting (a white glyph on the tint, lit from the top).
pub fn icon_square(ui: &mut Ui, _p: &Palette, icon: &str, tint: Color32, size: f32) {
    if theme::is_flat() {
        ui.label(icon_text(icon, size * 0.8).color(tint));
        return;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let corner = CornerRadius::same((size * 0.26) as u8);
    let painter = ui.painter();
    theme::drop_shadow(painter, rect, corner, 90);
    theme::bevel(
        painter,
        rect,
        corner,
        theme::shade(tint, 0.18),
        theme::shade(tint, -0.12),
        theme::shade(tint, -0.42),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon,
        FontId::new(size * 0.58, theme::icons()),
        Color32::WHITE,
    );
}

/// A bevelled face under the pointer, with the label centred on it.
fn face(ui: &mut Ui, text: RichText, top: Color32, bottom: Color32, border: Color32, height: f32, enabled: bool) -> Response {
    let galley = egui::WidgetText::from(text.clone()).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let padding = height * 0.55;
    let size = vec2(galley.size().x + 2.0 * padding, height);
    let (rect, response) =
        ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let hovered = enabled && response.hovered();
        let pressed = enabled && response.is_pointer_button_down_on();
        let (top, bottom, border) = if !enabled {
            (shade(top, 0.35), shade(bottom, 0.45), shade(border, 0.5))
        } else if pressed {
            (shade(top, -0.14), shade(bottom, -0.18), shade(border, -0.1))
        } else if hovered {
            (shade(top, 0.1), shade(bottom, 0.06), border)
        } else {
            (top, bottom, border)
        };
        if theme::is_flat() {
            // iOS 7: one rounded fill, no gloss, no shadow; press and hover just shift the shade.
            let base = theme::mix(top, bottom, 0.5);
            let fill = if pressed { shade(base, -0.10) } else if hovered { shade(base, 0.05) } else { base };
            painter.rect_filled(rect, CornerRadius::same(radius::FLAT_CONTROL), fill);
        } else {
            let corner = CornerRadius::same(radius::SMALL);
            theme::drop_shadow(painter, rect, corner, 160);
            theme::bevel(painter, rect, corner, top, bottom, border);
        }
        let text_pos = rect.center() - galley.size() * 0.5 + if pressed { vec2(0.0, 1.0) } else { Vec2::ZERO };
        painter.galley(text_pos, galley, Color32::PLACEHOLDER);
    }
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

fn shade(color: Color32, t: f32) -> Color32 {
    theme::shade(color, t)
}

/// The main action on a screen: the glossy blue pill.
pub fn primary(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    primary_enabled(ui, p, text, true)
}

pub fn primary_enabled(ui: &mut Ui, p: &Palette, text: &str, enabled: bool) -> Response {
    let color = if enabled { p.on_primary } else { p.on_surface_variant };
    let fill = if enabled { p.primary } else { p.container_highest };
    face(
        ui,
        RichText::new(text).color(color).size(15.0).family(theme::semibold()),
        shade(fill, 0.3),
        shade(fill, -0.12),
        shade(fill, -0.4),
        40.0,
        enabled,
    )
}

/// A secondary action: a white bevelled key.
pub fn tonal(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    tonal_enabled(ui, p, text, true)
}

pub fn tonal_enabled(ui: &mut Ui, p: &Palette, text: &str, enabled: bool) -> Response {
    if theme::is_flat() {
        // iOS 7's secondary action is plain blue text, not a key.
        let color = if enabled { p.primary } else { p.on_surface_variant };
        return ui
            .add(
                egui::Button::new(RichText::new(text).color(color).family(theme::medium()))
                    .frame(false)
                    .min_size(vec2(0.0, 32.0)),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let color = if enabled { p.on_surface } else { p.on_surface_variant };
    face(
        ui,
        RichText::new(text).color(color).family(theme::medium()),
        p.container,
        shade(p.container_high, -0.08),
        shade(p.outline, -0.18),
        38.0,
        enabled,
    )
}

/// A destructive confirmation ("Shut down", "Delete"): the red pill.
pub fn danger(ui: &mut Ui, text: &str) -> Response {
    let fill = theme::DANGER;
    face(
        ui,
        RichText::new(text).color(Color32::WHITE).family(theme::semibold()),
        shade(fill, 0.3),
        shade(fill, -0.12),
        shade(fill, -0.4),
        38.0,
        true,
    )
}

/// A low-emphasis action: coloured text only.
pub fn text_button(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let r = ui.add(
        egui::Button::new(RichText::new(text).color(p.primary).family(theme::semibold()))
            .frame(false)
            .min_size(vec2(0.0, 32.0)),
    );
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A round icon-only button.
pub fn icon_button(ui: &mut Ui, p: &Palette, icon: &str, tooltip: &str) -> Response {
    icon_button_sized(ui, p, icon, tooltip, 38.0, true)
}

pub fn icon_button_sized(ui: &mut Ui, p: &Palette, icon: &str, tooltip: &str, size: f32, enabled: bool) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::splat(size), if enabled { Sense::click() } else { Sense::hover() });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered() && enabled;
        if pressed || hovered {
            let corner = CornerRadius::same((size * 0.32) as u8);
            if theme::is_flat() {
                painter.rect_filled(rect, CornerRadius::same(radius::FLAT_CONTROL), p.container_high);
            } else {
                theme::drop_shadow(painter, rect, corner, 170);
                let top = if pressed { shade(p.container_high, -0.08) } else { p.container_low };
                theme::bevel(painter, rect, corner, top, p.container_high, p.outline);
            }
        }
        let color = if enabled { p.on_surface } else { p.on_surface_variant.gamma_multiply(0.5) };
        painter.text(rect.center(), Align2::CENTER_CENTER, icon, FontId::new(size * 0.46, theme::icons()), color);
    }
    let response = if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response };
    response.on_hover_text(tooltip)
}

/// A raised group of rows or content: one white table cell.
pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    if theme::is_flat() {
        return Frame::new()
            .fill(p.container)
            .corner_radius(CornerRadius::same(radius::FLAT_ROW))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                add(ui)
            })
            .inner;
    }
    let frame = Frame::new()
        .fill(p.container)
        .stroke(Stroke::new(1.0, shade(p.separator, -0.08)))
        .corner_radius(CornerRadius::same(radius::CARD))
        .inner_margin(Margin::same(18));
    frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// A group header above a card ("Display", "Controls"): the small blue-grey caps of iOS 6.
pub fn section(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(14.0);
    ui.label(RichText::new(text).font(theme::label()).color(p.on_surface_variant));
    ui.add_space(2.0);
}

pub fn status_dot(ui: &mut Ui, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().circle_filled(rect.center(), size / 2.0, color);
}

/// An on/off switch, as iOS 6 drew it: a bevelled track and a white knob.
pub fn switch(ui: &mut Ui, p: &Palette, on: &mut bool) -> Response {
    let size = vec2(51.0, 31.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(response.id, *on, 0.16);
    let painter = ui.painter();
    let corner = CornerRadius::same(15);
    if theme::is_flat() {
        let track = if *on { theme::ACCENT } else { p.container_highest };
        painter.rect_filled(rect, corner, track);
        let x = egui::lerp(rect.left() + 15.0..=rect.right() - 15.0, t);
        let center = egui::pos2(x, rect.center().y);
        painter.circle_filled(center + vec2(0.0, 0.8), 13.0, Color32::from_black_alpha(38));
        painter.circle_filled(center, 13.0, Color32::WHITE);
        return response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    theme::drop_shadow(painter, rect, corner, 100);
    let (top, bottom) = if *on {
        (shade(p.primary, 0.4), shade(p.primary, -0.18))
    } else {
        (shade(p.container_high, 0.25), shade(p.container_highest, -0.12))
    };
    theme::gradient(painter, rect, corner, top, bottom);
    theme::gloss(painter, rect, corner, 34);
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(1.0, Color32::from_black_alpha(if *on { 46 } else { 60 })),
        egui::StrokeKind::Inside,
    );
    let center = egui::pos2(egui::lerp(rect.left() + 15.0..=rect.right() - 15.0, t), rect.center().y);
    // The knob: a white disc, a faint shade under it and a thin rim.
    painter.circle_filled(center + vec2(0.0, 1.6), 12.3, Color32::from_black_alpha(34));
    painter.circle_filled(center, 12.3, Color32::WHITE);
    painter.circle_stroke(center, 12.3, Stroke::new(1.0, Color32::from_black_alpha(50)));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A row of mutually exclusive choices. Returns true when the choice changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, p: &Palette, value: &mut T, options: &[(T, &str)]) -> bool {
    let options: Vec<(T, &str, &str)> = options.iter().map(|&(v, text)| (v, text, "")).collect();
    segmented_tips(ui, p, value, &options)
}

/// The same, each choice with a tooltip saying what it does (none where empty).
pub fn segmented_tips<T: PartialEq + Copy>(
    ui: &mut Ui,
    p: &Palette,
    value: &mut T,
    options: &[(T, &str, &str)],
) -> bool {
    let mut changed = false;
    let font = FontId::new(13.0, theme::medium());
    // Measured up front: a frame grown from its contents spans the whole free width of a right-aligned row.
    let widths: Vec<f32> = options
        .iter()
        .map(|(_, text, _)| {
            let galley = ui.painter().layout_no_wrap((*text).to_owned(), font.clone(), p.on_surface);
            galley.size().x + 30.0
        })
        .collect();
    let total = widths.iter().sum::<f32>() + 4.0;
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(vec2(total, 32.0), layout, |ui| {
        let (frame, _) = ui.allocate_exact_size(vec2(total, 32.0), Sense::hover());
        let track = CornerRadius::same(if theme::is_flat() { radius::FLAT_CONTROL } else { 7 });
        if theme::is_flat() {
            ui.painter().rect_filled(frame, track, p.container_highest);
        } else {
            theme::bevel(
                ui.painter(),
                frame,
                track,
                shade(p.container_highest, 0.25),
                shade(p.container_highest, -0.16),
                shade(p.outline, -0.05),
            );
        }
        let mut x = frame.left() + 2.0;
        ui.scope(|ui| {
            for ((option, text, tip), width) in options.iter().zip(&widths) {
                let selected = *value == *option;
                let rect = egui::Rect::from_min_size(egui::pos2(x, frame.top() + 2.0), vec2(*width, 28.0));
                let id = egui::Id::unique(("segment", text, rect.min.x.round() as i32, rect.min.y.round() as i32));
                let r = ui.interact(rect, id, Sense::click());
                let painter = ui.painter();
                if selected {
                    let inner = rect.shrink(1.0);
                    if theme::is_flat() {
                        painter.rect_filled(inner, CornerRadius::same(radius::FLAT_CONTROL.saturating_sub(1)), p.container);
                        painter.rect_stroke(
                            inner,
                            CornerRadius::same(radius::FLAT_CONTROL.saturating_sub(1)),
                            Stroke::new(1.0, p.outline),
                            egui::StrokeKind::Inside,
                        );
                    } else {
                        theme::drop_shadow(painter, inner, CornerRadius::same(6), 85);
                        theme::bevel(
                            painter,
                            inner,
                            CornerRadius::same(6),
                            Color32::WHITE,
                            shade(p.container_highest, 0.12),
                            shade(p.outline, -0.12),
                        );
                    }
                } else if !theme::is_flat() {
                    // The hairline between unselected segments.
                    painter.vline(
                        rect.left(),
                        rect.top() + 6.0..=rect.bottom() - 6.0,
                        Stroke::new(1.0, shade(p.outline, 0.25).gamma_multiply(0.6)),
                    );
                }
                let color = if selected { p.on_surface } else { p.on_surface_variant };
                painter.text(rect.center(), Align2::CENTER_CENTER, *text, font.clone(), color);
                let mut r = r;
                if !tip.is_empty() {
                    r = r.on_hover_text(*tip);
                }
                if r.clicked() && !selected {
                    *value = *option;
                    changed = true;
                }
                x += width;
            }
        });
    });
    changed
}

/// A filter choice among several (chart type, sort order): a pill, filled when selected.
pub fn chip(ui: &mut Ui, p: &Palette, selected: bool, text: &str) -> Response {
    let fill = if selected { p.primary } else { p.container_low };
    let color = if selected { p.on_primary } else { p.on_surface };
    let r = face(
        ui,
        RichText::new(text).size(13.0).family(theme::medium()).color(color),
        shade(fill, 0.25),
        shade(fill, -0.1),
        if selected { shade(fill, -0.42) } else { p.outline },
        30.0,
        true,
    );
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A chip that opens a menu: its current choice and a caret.
pub fn chip_menu(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let mut job = egui::text::LayoutJob::default();
    let format = |font: FontId| egui::TextFormat {
        font_id: font,
        color: p.on_surface,
        valign: egui::Align::Center,
        ..Default::default()
    };
    job.append(text, 0.0, format(FontId::new(13.0, theme::medium())));
    job.append(super::icons::CARET_DOWN, 6.0, format(FontId::new(13.0, theme::icons())));
    let galley = ui.painter().layout_job(job);
    let size = vec2(galley.size().x + 26.0, 30.0);
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = r.hovered();
        if theme::is_flat() {
            let fill = if hovered { p.container_high } else { p.container_low };
            ui.painter().rect_filled(rect, CornerRadius::same(radius::FLAT_CONTROL), fill);
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(radius::FLAT_CONTROL),
                Stroke::new(1.0, p.outline),
                egui::StrokeKind::Inside,
            );
        } else {
            theme::bevel(
                ui.painter(),
                rect,
                CornerRadius::same(radius::SMALL),
                if hovered { Color32::WHITE } else { p.container_low },
                p.container_high,
                p.outline,
            );
        }
        ui.painter().galley(rect.center() - galley.size() * 0.5, galley, Color32::PLACEHOLDER);
    }
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One button of the dock under the device: icon over a small label.
pub fn dock_button(
    ui: &mut Ui,
    p: &Palette,
    icon: &str,
    label: &str,
    enabled: bool,
    tint: Option<Color32>,
) -> Response {
    let size = vec2(72.0, 54.0);
    let (rect, response) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let alpha = if enabled { 1.0 } else { 0.38 };
    if response.hovered() && enabled {
        if theme::is_flat() {
            ui.painter().rect_filled(rect, CornerRadius::same(radius::FLAT_CONTROL), p.container_high);
        } else {
            theme::bevel(
                ui.painter(),
                rect,
                CornerRadius::same(radius::ROW),
                p.container_low,
                p.container_high,
                p.outline_variant,
            );
        }
    }
    let color = tint.unwrap_or(p.on_surface).gamma_multiply(alpha);
    ui.painter().text(
        rect.center() - vec2(0.0, 8.0),
        Align2::CENTER_CENTER,
        icon,
        FontId::new(22.0, theme::icons()),
        color,
    );
    ui.painter().text(
        rect.center() + vec2(0.0, 15.0),
        Align2::CENTER_CENTER,
        label,
        FontId::new(11.5, theme::medium()),
        tint.unwrap_or(p.on_surface_variant).gamma_multiply(alpha),
    );
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// A rounded progress bar; indeterminate (a moving segment) when `fraction` is `None`.
pub fn progress(ui: &mut Ui, p: &Palette, fraction: Option<f32>, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 10.0), Sense::hover());
    let painter = ui.painter();
    if theme::is_flat() {
        let track = egui::Rect::from_center_size(rect.center(), vec2(rect.width(), 4.0));
        painter.rect_filled(track, CornerRadius::same(2), p.container_highest);
        if let Some(f) = fraction {
            let mut fill = track;
            fill.set_width((track.width() * f.clamp(0.0, 1.0)).max(4.0));
            painter.rect_filled(fill, CornerRadius::same(2), p.primary);
        } else {
            let t = (ui.input(|i| i.time) * 0.8).fract() as f32;
            let seg = track.width() * 0.3;
            let x0 = track.left() + (track.width() + seg) * t - seg;
            let fill = egui::Rect::from_min_max(
                egui::pos2(x0.max(track.left()), track.top()),
                egui::pos2((x0 + seg).min(track.right()), track.bottom()),
            );
            if fill.width() > 2.0 {
                painter.rect_filled(fill, CornerRadius::same(2), p.primary);
            }
            ui.ctx().request_repaint();
        }
        return;
    }
    let corner = CornerRadius::same(5);
    theme::bevel(painter, rect, corner, shade(p.container_highest, 0.2), shade(p.container_highest, -0.14), p.outline);
    let bar = rect.shrink(2.0);
    match fraction {
        Some(f) => {
            let mut fill = bar;
            fill.set_width((bar.width() * f.clamp(0.0, 1.0)).max(8.0));
            theme::bevel(painter, fill, corner, shade(p.primary, 0.45), shade(p.primary, -0.14), shade(p.primary, -0.4));
        }
        None => {
            let t = (ui.input(|i| i.time) * 0.8).fract() as f32;
            let seg = bar.width() * 0.3;
            let x0 = bar.left() + (bar.width() + seg) * t - seg;
            let fill = egui::Rect::from_min_max(
                egui::pos2(x0.max(bar.left()), bar.top()),
                egui::pos2((x0 + seg).min(bar.right()), bar.bottom()),
            );
            if fill.width() > 2.0 {
                theme::bevel(painter, fill, corner, shade(p.primary, 0.45), shade(p.primary, -0.14), shade(p.primary, -0.4));
            }
            ui.ctx().request_repaint();
        }
    }
}

/// A round busy indicator in the primary colour.
pub fn spinner(ui: &mut Ui, p: &Palette, size: f32) {
    ui.add(egui::Spinner::new().size(size).color(p.primary));
}

/// A dialog's actions, right-aligned in a row of their own height (a right-to-left layout alone takes all the
/// height a modal offers, which made dialogs tall with their buttons floating in the middle).
pub fn dialog_buttons<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 40.0), layout, add).inner
}

/// A row in a settings card: icon, title, subtitle, and a trailing control.
pub fn setting_row<R>(
    ui: &mut Ui,
    p: &Palette,
    icon: &str,
    title: &str,
    subtitle: &str,
    trailing: impl FnOnce(&mut Ui) -> R,
) -> R {
    // The trailing control's width, as laid out last frame.
    let id = ui.scope_id().with(("setting-row", title));
    let reserved = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(150.0);
    ui.horizontal(|ui| {
        ui.set_min_height(48.0);
        ui.add_space(2.0);
        icon_square(ui, p, icon, p.primary, 26.0);
        ui.add_space(6.0);
        ui.vertical(|ui| {
            // Leave the trailing control its room: a long subtitle wraps instead of running under it.
            ui.set_max_width((ui.available_width() - reserved - 16.0).max(120.0));
            ui.add_space(if subtitle.is_empty() { 14.0 } else { 4.0 });
            ui.label(RichText::new(title).size(14.5).family(theme::semibold()));
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(12.5).color(p.on_surface_variant));
            }
        });
        let trailing = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
        let width = trailing.response.rect.width();
        if (width - reserved).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(id, width));
            ui.ctx().request_discard(tr!("a settings row's control changed width"));
        }
        trailing.inner
    })
    .inner
}

/// A key or mouse action, drawn as a key cap (the Controls dialog).
pub fn key_cap(ui: &mut Ui, p: &Palette, keys: &str) {
    let font = FontId::new(13.0, theme::medium());
    let galley = ui.painter().layout_no_wrap(keys.to_owned(), font, p.on_surface);
    let size = galley.size() + vec2(18.0, 8.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let corner = CornerRadius::same(5);
    let painter = ui.painter();
    if theme::is_flat() {
        painter.rect_filled(rect, corner, p.container_high);
        painter.rect_stroke(rect, corner, Stroke::new(1.0, p.outline), egui::StrokeKind::Inside);
    } else {
        theme::drop_shadow(painter, rect, corner, 145);
        theme::bevel(painter, rect, corner, Color32::WHITE, shade(p.container_highest, 0.12), p.outline);
    }
    painter.galley(rect.center() - galley.size() * 0.5, galley, Color32::PLACEHOLDER);
}

/// A page's navigation bar: the glossy blue strip with a back button and the page's name in white.
/// Returns true when the back button was clicked.
pub fn nav_bar(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str, back_tooltip: &str) -> bool {
    let width = ui.available_width();
    let tall = if subtitle.is_empty() { 46.0 } else { 62.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(width, tall), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let painter = ui.painter();
    if theme::is_flat() {
        // iOS 7: a plain bar, a hairline under it, and a blue chevron for Back.
        painter.rect_filled(rect, CornerRadius::ZERO, p.chrome_top);
        painter.hline(
            rect.left()..=rect.right(),
            rect.bottom(),
            Stroke::new(1.0, p.separator),
        );
        let back_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 24.0, rect.center().y),
            Vec2::splat(tall),
        );
        let back = ui.interact(back_rect, egui::Id::unique(("nav-back", title)), Sense::click());
        painter.text(
            back_rect.center(),
            Align2::CENTER_CENTER,
            super::icons::BACK,
            FontId::new(19.0, theme::icons()),
            if back.hovered() { shade(p.primary, 0.25) } else { p.primary },
        );
        let text_left = back_rect.right() + 4.0;
        if subtitle.is_empty() {
            painter.text(
                egui::pos2(text_left, rect.center().y),
                Align2::LEFT_CENTER,
                title,
                theme::chrome_title(),
                p.on_chrome,
            );
        } else {
            painter.text(
                egui::pos2(text_left, rect.center().y - 9.0),
                Align2::LEFT_CENTER,
                title,
                theme::chrome_title(),
                p.on_chrome,
            );
            painter.text(
                egui::pos2(text_left, rect.center().y + 10.0),
                Align2::LEFT_CENTER,
                subtitle,
                FontId::new(12.0, egui::FontFamily::Proportional),
                p.on_surface_variant,
            );
        }
        let back = back.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(back_tooltip);
        return back.clicked();
    }
    let corner = CornerRadius::same(radius::ROW);
    theme::drop_shadow(painter, rect, corner, 170);
    theme::gradient_smooth(painter, rect, corner, p.chrome_top, p.chrome_bottom);
    theme::gloss(painter, rect, corner, 60);
    painter.hline(
        rect.left() + 8.0..=rect.right() - 8.0,
        rect.top() + 1.0,
        egui::Stroke::new(1.0, Color32::from_white_alpha(120)),
    );
    painter.rect_stroke(
        rect,
        corner,
        egui::Stroke::new(1.0, theme::shade(p.chrome_bottom, -0.42)),
        egui::StrokeKind::Inside,
    );
    // The back button: a small glassy blue square with a white chevron.
    let back_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 26.0, rect.center().y),
        Vec2::splat(if tall > 46.0 { 32.0 } else { 28.0 }),
    );
    let back = ui.interact(back_rect, egui::Id::unique(("nav-back", title)), Sense::click());
    painter.rect_filled(back_rect, CornerRadius::same(7), Color32::from_white_alpha(if back.hovered() { 46 } else { 24 }));
    painter.rect_stroke(
        back_rect,
        CornerRadius::same(7),
        Stroke::new(1.0, Color32::from_white_alpha(120)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        back_rect.center(),
        Align2::CENTER_CENTER,
        super::icons::BACK,
        FontId::new(16.0, theme::icons()),
        p.on_chrome,
    );
    let text_left = back_rect.right() + 12.0;
    if subtitle.is_empty() {
        painter.text(
            egui::pos2(text_left, rect.center().y),
            Align2::LEFT_CENTER,
            title,
            theme::chrome_title(),
            p.on_chrome,
        );
    } else {
        painter.text(
            egui::pos2(text_left, rect.center().y - 9.0),
            Align2::LEFT_CENTER,
            title,
            theme::chrome_title(),
            p.on_chrome,
        );
        painter.text(
            egui::pos2(text_left, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            subtitle,
            FontId::new(12.0, egui::FontFamily::Proportional),
            p.on_chrome.gamma_multiply(0.8),
        );
    }
    let back = back.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(back_tooltip);
    back.clicked()
}

pub fn muted(p: &Palette, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(p.on_surface_variant)
}

/// An icon followed by a label, each in its own font (Inter's private-use glyphs overlap Phosphor's codepoints, so
/// the two never share a text run). `color` of `None` follows the widget's text colour.
pub fn icon_label(icon: &str, text: &str, color: Option<Color32>) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let format = |font: FontId| egui::TextFormat {
        font_id: font,
        color: color.unwrap_or(Color32::PLACEHOLDER),
        valign: egui::Align::Center,
        ..Default::default()
    };
    job.append(icon, 0.0, format(FontId::new(16.0, theme::icons())));
    job.append(text, 10.0, format(FontId::new(14.0, egui::FontFamily::Proportional)));
    job
}
