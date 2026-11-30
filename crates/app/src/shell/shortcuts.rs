//! Shared shortcut presentation, preserving toolkit notation and typography.

use gpui_kit::component::{ActiveTheme, kbd::Kbd};
use gpui_kit::{Action, App, Div, IntoElement, Keystroke, ParentElement, Styled, div, relative};
use gpui_kit::prelude::FluentBuilder;

/// Uniform keycap names for the symbol zoom keys.
///
/// A literal `+` or `-` formats as "Ctrl++" and reads as noise, so the four
/// zoom commands display named keys instead: Ctrl+Plus, Ctrl+Shift+Plus,
/// Ctrl+Minus, Ctrl+Shift+Minus.
pub(super) fn zoom_keycap(action: &dyn Action) -> Option<Kbd> {
    zoom_key_stroke(action).map(Kbd::new)
}

fn zoom_key_stroke(action: &dyn Action) -> Option<Keystroke> {
    use super::plot::navigation_ui::{FrequencyZoomIn, FrequencyZoomOut, ZoomIn, ZoomOut};
    let stroke = if action.as_any().is::<ZoomIn>() {
        "ctrl-plus"
    } else if action.as_any().is::<ZoomOut>() {
        "ctrl-minus"
    } else if action.as_any().is::<FrequencyZoomIn>() {
        "ctrl-shift-plus"
    } else if action.as_any().is::<FrequencyZoomOut>() {
        "ctrl-shift-minus"
    } else {
        return None;
    };
    Keystroke::parse(stroke).ok()
}

/// Keep the keycap beside the title's first line, including wrapped titles.
pub(super) fn tooltip_header(
    title: impl IntoElement,
    shortcut: Option<Kbd>,
    cx: &App,
) -> Div {
    div()
        .flex()
        .items_start()
        .gap_3()
        .child(div().flex_1().min_w_0().child(title))
        .when_some(shortcut, |header, shortcut| {
            // The inherited title line box is taller than Kbd's padded line box.
            // Native text measurements require a five-pixel inset at the default
            // 16px rem. Keep the optical correction scaled with the typography.
            header.child(keycap(shortcut, cx).mt(gpui_kit::rems(5. / 16.)))
        })
}

pub(super) fn keycap(shortcut: Kbd, cx: &App) -> Kbd {
    let theme = cx.theme();
    // Kbd replaces its whole text refinement: retain all of its text defaults.
    shortcut
        .text_center()
        .line_height(relative(1.))
        .text_xs()
        .whitespace_normal()
        .text_color(theme.muted_foreground.blend(theme.foreground.opacity(0.2)))
        .border_color(theme.border.blend(theme.foreground.opacity(0.15)))
}

#[cfg(test)]
#[path = "shortcuts_test.rs"]
mod tests;
