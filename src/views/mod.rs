pub mod base64;
pub mod float;
pub mod hash;
pub mod hex;
pub mod password;
pub mod qr;
pub mod radix;
pub mod regex;
pub mod settings;

use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex};
use gpui_kit::{
    App, ClickEvent, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

#[cfg(target_os = "macos")]
pub const TOP_BAR_HEIGHT: f32 = 58.0;
#[cfg(not(target_os = "macos"))]
pub const TOP_BAR_HEIGHT: f32 = 48.0;

/// Unified top bar with a 1px bottom hairline divider (Plan A).
pub fn top_bar(cx: &App) -> Div {
    h_flex()
        .w_full()
        .h(px(TOP_BAR_HEIGHT))
        .flex_shrink_0()
        .px_5()
        .when(cfg!(target_os = "macos"), |this| this.pt(px(12.0)))
        .gap_3()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
}

/// Subtle uppercase muted pane header (e.g. `PLAIN TEXT`, `MATCHES · 2`).
pub fn pane_header(
    title: impl Into<SharedString>,
    right_slot: Option<gpui_kit::AnyElement>,
    cx: &App,
) -> Div {
    let title: SharedString = title.into();
    h_flex()
        .w_full()
        .h(px(34.0))
        .flex_shrink_0()
        .px_4()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(cx.theme().muted_foreground)
                .child(title),
        )
        .when_some(right_slot, |this, slot| this.child(slot))
}

/// Compact segmented toggle pill used inside top bars (`i`, `m`, `s`, `BE`, `LE`, algorithms, etc.).
pub fn pill_toggle(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label: SharedString = label.into();
    let bg = if active {
        cx.theme().primary.opacity(0.18)
    } else {
        gpui_kit::transparent_black()
    };
    let fg = if active {
        cx.theme().foreground
    } else {
        cx.theme().muted_foreground
    };
    let border = if active {
        cx.theme().primary.opacity(0.45)
    } else {
        gpui_kit::transparent_black()
    };

    div()
        .id(id)
        .px_2p5()
        .py_1()
        .rounded(px(6.0))
        .text_xs()
        .font_medium()
        .bg(bg)
        .text_color(fg)
        .border_1()
        .border_color(border)
        .hover(|s| s.bg(cx.theme().secondary).text_color(cx.theme().foreground))
        .on_click(on_click)
        .child(label)
}

/// Subtle footer status bar (1px top hairline, muted caption or error).
pub fn status_bar(text: impl Into<SharedString>, is_error: bool, cx: &App) -> Div {
    let text: SharedString = text.into();
    let color = if is_error {
        cx.theme().danger
    } else {
        cx.theme().muted_foreground
    };

    h_flex()
        .w_full()
        .h(px(30.0))
        .flex_shrink_0()
        .px_4()
        .items_center()
        .border_t_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .child(div().text_xs().text_color(color).child(text))
}
