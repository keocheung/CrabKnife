use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, div, px,
};

use crate::core::float::Endian;
use crate::core::radix::{
    IntegerWidth, decode_binary_text, decode_hex_text, decode_octal_text, encode_signed_text,
};
use crate::views::{pane_header, pill_toggle, status_bar, top_bar};

pub struct RadixView {
    signed_input: Entity<InputState>,
    hex_input: Entity<TextareaState>,
    octal_input: Entity<TextareaState>,
    binary_input: Entity<TextareaState>,
    width: IntegerWidth,
    endian: Endian,
    error: Option<String>,
    syncing: bool,
    _subscriptions: Vec<Subscription>,
}

impl RadixView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_signed = "-20";
        let width = IntegerWidth::Bits16;
        let endian = Endian::Big;
        let encoded = encode_signed_text(initial_signed, width, endian)
            .expect("default signed integer should encode");

        let signed_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Type a signed decimal integer")
                .default_value(initial_signed)
        });
        let hex_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Type hex bytes, e.g. FF EC")
                .default_value(encoded.hex)
        });
        let octal_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Type octal bytes, e.g. 377 354")
                .default_value(encoded.octal)
        });
        let binary_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Type bits, e.g. 11111111 11101100")
                .default_value(encoded.binary)
        });

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &signed_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing {
                    this.update_from_signed(window, cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &hex_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing {
                    this.update_from_hex(window, cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &octal_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing {
                    this.update_from_octal(window, cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &binary_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing {
                    this.update_from_binary(window, cx);
                }
            },
        ));

        Self {
            signed_input,
            hex_input,
            octal_input,
            binary_input,
            width,
            endian,
            error: None,
            syncing: false,
            _subscriptions: subscriptions,
        }
    }

    fn update_from_signed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.signed_input.read(cx).value().to_string();
        match encode_signed_text(&text, self.width, self.endian) {
            Ok(encoded) => {
                self.error = None;
                self.syncing = true;
                self.hex_input
                    .update(cx, |s, cx| s.set_value(encoded.hex, window, cx));
                self.octal_input
                    .update(cx, |s, cx| s.set_value(encoded.octal, window, cx));
                self.binary_input
                    .update(cx, |s, cx| s.set_value(encoded.binary, window, cx));
                self.syncing = false;
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }

    fn update_from_hex(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.hex_input.read(cx).value().to_string();
        match decode_hex_text(&text, self.width, self.endian) {
            Ok(decoded) => {
                self.error = None;
                self.syncing = true;
                self.signed_input
                    .update(cx, |s, cx| s.set_value(decoded.signed, window, cx));
                self.octal_input
                    .update(cx, |s, cx| s.set_value(decoded.octal, window, cx));
                self.binary_input
                    .update(cx, |s, cx| s.set_value(decoded.binary, window, cx));
                self.syncing = false;
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }

    fn update_from_octal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.octal_input.read(cx).value().to_string();
        match decode_octal_text(&text, self.width, self.endian) {
            Ok(decoded) => {
                self.error = None;
                self.syncing = true;
                self.signed_input
                    .update(cx, |s, cx| s.set_value(decoded.signed, window, cx));
                self.hex_input
                    .update(cx, |s, cx| s.set_value(decoded.hex, window, cx));
                self.binary_input
                    .update(cx, |s, cx| s.set_value(decoded.binary, window, cx));
                self.syncing = false;
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }

    fn update_from_binary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.binary_input.read(cx).value().to_string();
        match decode_binary_text(&text, self.width, self.endian) {
            Ok(decoded) => {
                self.error = None;
                self.syncing = true;
                self.signed_input
                    .update(cx, |s, cx| s.set_value(decoded.signed, window, cx));
                self.hex_input
                    .update(cx, |s, cx| s.set_value(decoded.hex, window, cx));
                self.octal_input
                    .update(cx, |s, cx| s.set_value(decoded.octal, window, cx));
                self.syncing = false;
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }
}

impl Render for RadixView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mono_font = cx.theme().mono_font_family.clone();
        let mono_size = cx.theme().mono_font_size;

        let signed_val = self.signed_input.read(cx).value();
        let hex_val = self.hex_input.read(cx).value();
        let octal_val = self.octal_input.read(cx).value();
        let binary_val = self.binary_input.read(cx).value();

        let controls = h_flex()
            .gap_3()
            .items_center()
            .child(
                h_flex()
                    .gap_1()
                    .children(IntegerWidth::ALL.into_iter().map(|w| {
                        pill_toggle(
                            ("radix-width", w as usize),
                            w.label(),
                            self.width == w,
                            cx,
                            cx.listener(move |this, _, window, cx| {
                                this.width = w;
                                this.update_from_signed(window, cx);
                            }),
                        )
                    })),
            )
            .child(div().w(px(1.0)).h(px(16.0)).bg(cx.theme().border))
            .child(h_flex().gap_1().children(Endian::ALL.into_iter().map(|e| {
                pill_toggle(
                    ("radix-endian", e as usize),
                    e.short_label(),
                    self.endian == e,
                    cx,
                    cx.listener(move |this, _, window, cx| {
                        this.endian = e;
                        this.update_from_signed(window, cx);
                    }),
                )
            })));

        let status_text = if let Some(err) = &self.error {
            err.clone()
        } else {
            format!(
                "{} byte(s) · signed two's-complement · {}",
                self.width.byte_len(),
                self.endian.label()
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
                            .child("Radix Converter"),
                    )
                    .child(controls),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .child(
                        v_flex()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .child(pane_header(
                                "SIGNED DECIMAL",
                                Some(
                                    Clipboard::new("copy-radix-signed")
                                        .value(signed_val)
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .child(
                                div()
                                    .px_4()
                                    .py_2()
                                    .font_family(mono_font.clone())
                                    .text_size(mono_size)
                                    .child(Input::new(&self.signed_input).appearance(false)),
                            ),
                    )
                    .child(
                        h_flex()
                            .flex_1()
                            .min_h(px(0.0))
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .child(
                                v_flex()
                                    .flex_1()
                                    .h_full()
                                    .min_w(px(0.0))
                                    .border_r_1()
                                    .border_color(cx.theme().border)
                                    .child(pane_header(
                                        "HEX BYTES",
                                        Some(
                                            Clipboard::new("copy-radix-hex")
                                                .value(hex_val)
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
                                                Textarea::new(&self.hex_input)
                                                    .appearance(false)
                                                    .h_full(),
                                            ),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .h_full()
                                    .min_w(px(0.0))
                                    .child(pane_header(
                                        "OCTAL BYTES",
                                        Some(
                                            Clipboard::new("copy-radix-octal")
                                                .value(octal_val)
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
                                                Textarea::new(&self.octal_input)
                                                    .appearance(false)
                                                    .h_full(),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_h(px(0.0))
                            .child(pane_header(
                                "BINARY",
                                Some(
                                    Clipboard::new("copy-radix-binary")
                                        .value(binary_val)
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
                                        Textarea::new(&self.binary_input)
                                            .appearance(false)
                                            .h_full(),
                                    ),
                            ),
                    ),
            )
            .child(status_bar(status_text, self.error.is_some(), cx))
    }
}
