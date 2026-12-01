use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, div, px,
};

use crate::core::hex::{TextEncoding, decode_bytes, hex_to_bytes};
use crate::views::{pane_header, pill_toggle, status_bar, top_bar};

pub struct HexView {
    hex_input: Entity<TextareaState>,
    decoded_output: Entity<TextareaState>,
    encoding: TextEncoding,
    decoded_byte_count: usize,
    _subscriptions: Vec<Subscription>,
}

impl HexView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_hex = "48656c6c6f2c20527573744b6e69666521";
        let bytes = hex_to_bytes(initial_hex);
        let decoded_byte_count = bytes.len();
        let initial_decoded = decode_bytes(&bytes, TextEncoding::Utf8);

        let hex_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(
                    "Paste hexadecimal text (0x prefixes and non-hex characters ignored)...",
                )
                .default_value(initial_hex)
        });
        let decoded_output =
            cx.new(|cx| TextareaState::new(window, cx).default_value(initial_decoded));

        let sub = cx.subscribe_in(
            &hex_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.recompute(window, cx);
                }
            },
        );

        Self {
            hex_input,
            decoded_output,
            encoding: TextEncoding::Utf8,
            decoded_byte_count,
            _subscriptions: vec![sub],
        }
    }

    fn recompute(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hex = self.hex_input.read(cx).value().to_string();
        let bytes = hex_to_bytes(&hex);
        self.decoded_byte_count = bytes.len();
        let decoded = decode_bytes(&bytes, self.encoding);
        self.decoded_output
            .update(cx, |s, cx| s.set_value(decoded, window, cx));
        cx.notify();
    }
}

impl Render for HexView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let decoded_val = self.decoded_output.read(cx).value();
        let mono_font = cx.theme().mono_font_family.clone();
        let mono_size = cx.theme().mono_font_size;

        let encoding_pills = h_flex()
            .gap_1()
            .children(TextEncoding::ALL.into_iter().map(|enc| {
                let active = self.encoding == enc;
                pill_toggle(
                    ("hex-enc", enc as usize),
                    enc.label(),
                    active,
                    cx,
                    cx.listener(move |this, _, window, cx| {
                        this.encoding = enc;
                        this.recompute(window, cx);
                    }),
                )
            }));

        let status_text = format!(
            "{} byte{} decoded ({}). Non-hex characters are ignored.",
            self.decoded_byte_count,
            if self.decoded_byte_count == 1 {
                ""
            } else {
                "s"
            },
            self.encoding.label()
        );

        v_flex()
            .size_full()
            .child(
                top_bar(cx)
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child("Hex to String"),
                    )
                    .child(encoding_pills),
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
                            .child(pane_header("HEX INPUT", None, cx))
                            .child(
                                div()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .p_2()
                                    .font_family(mono_font.clone())
                                    .text_size(mono_size)
                                    .child(
                                        Textarea::new(&self.hex_input).appearance(false).h_full(),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .h_full()
                            .min_w(px(0.0))
                            .child(pane_header(
                                "DECODED STRING",
                                Some(
                                    Clipboard::new("copy-hex-decoded")
                                        .value(decoded_val)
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
                                        Textarea::new(&self.decoded_output)
                                            .appearance(false)
                                            .readonly(true)
                                            .h_full(),
                                    ),
                            ),
                    ),
            )
            .child(status_bar(status_text, false, cx))
    }
}
