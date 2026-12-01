use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, div, px,
};

use crate::core::base64::{decode_text, encode_text};
use crate::views::{pane_header, status_bar, top_bar};

pub struct Base64View {
    plain_input: Entity<TextareaState>,
    base64_input: Entity<TextareaState>,
    decode_error: Option<String>,
    byte_count: usize,
    syncing: bool,
    _subscriptions: Vec<Subscription>,
}

impl Base64View {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_plain = "Hello, CrabKnife!";
        let initial_b64 = encode_text(initial_plain);

        let plain_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Type plain text...")
                .default_value(initial_plain)
        });
        let base64_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Type Base64 text...")
                .default_value(initial_b64)
        });

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &plain_input,
            window,
            |this, state, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing {
                    let plain = state.read(cx).value().to_string();
                    this.byte_count = plain.len();
                    this.decode_error = None;
                    let encoded = encode_text(&plain);
                    this.syncing = true;
                    this.base64_input
                        .update(cx, |s, cx| s.set_value(encoded, window, cx));
                    this.syncing = false;
                    cx.notify();
                }
            },
        ));

        subscriptions.push(cx.subscribe_in(
            &base64_input,
            window,
            |this, state, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing {
                    let b64 = state.read(cx).value().to_string();
                    match decode_text(&b64) {
                        Ok(plain) => {
                            this.byte_count = plain.len();
                            this.decode_error = None;
                            this.syncing = true;
                            this.plain_input
                                .update(cx, |s, cx| s.set_value(plain, window, cx));
                            this.syncing = false;
                        }
                        Err(error) => {
                            this.decode_error = Some(error);
                        }
                    }
                    cx.notify();
                }
            },
        ));

        Self {
            plain_input,
            base64_input,
            decode_error: None,
            byte_count: initial_plain.len(),
            syncing: false,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for Base64View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let plain_val = self.plain_input.read(cx).value();
        let b64_val = self.base64_input.read(cx).value();
        let mono_font = cx.theme().mono_font_family.clone();
        let mono_size = cx.theme().mono_font_size;

        let status_text = if let Some(err) = &self.decode_error {
            err.clone()
        } else {
            format!(
                "{} byte(s) encoded · Standard Base64 (UTF-8)",
                self.byte_count
            )
        };

        v_flex()
            .size_full()
            .child(
                top_bar(cx)
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child("Base64"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("Edit either pane for live two-way conversion"),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .child(
                        v_flex()
                            .flex_1()
                            .h_full()
                            .min_w(px(0.0))
                            .border_r_1()
                            .border_color(cx.theme().border)
                            .child(pane_header(
                                "PLAIN TEXT",
                                Some(
                                    Clipboard::new("copy-b64-plain")
                                        .value(plain_val)
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .p_2()
                                    .font_family(mono_font.clone())
                                    .text_size(mono_size)
                                    .child(
                                        Textarea::new(&self.plain_input).appearance(false).h_full(),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .h_full()
                            .min_w(px(0.0))
                            .child(pane_header(
                                "BASE64",
                                Some(
                                    Clipboard::new("copy-b64-encoded")
                                        .value(b64_val)
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .p_2()
                                    .font_family(mono_font)
                                    .text_size(mono_size)
                                    .child(
                                        Textarea::new(&self.base64_input)
                                            .appearance(false)
                                            .h_full(),
                                    ),
                            ),
                    ),
            )
            .child(status_bar(status_text, self.decode_error.is_some(), cx))
    }
}
