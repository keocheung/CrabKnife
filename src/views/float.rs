use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, div, px,
};

use crate::core::float::{
    Endian, FloatPrecision, decode_binary_text, decode_hex_text, encode_decimal_text,
};
use crate::views::{pane_header, pill_toggle, status_bar, top_bar};

pub struct FloatView {
    decimal_input: Entity<InputState>,
    hex_input: Entity<InputState>,
    binary_input: Entity<TextareaState>,
    precision: FloatPrecision,
    endian: Endian,
    error: Option<String>,
    syncing: bool,
    _subscriptions: Vec<Subscription>,
}

impl FloatView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_decimal = "3.1415926";
        let precision = FloatPrecision::Single;
        let endian = Endian::Big;
        let encoded = encode_decimal_text(initial_decimal, precision, endian)
            .expect("default floating-point value should encode");

        let decimal_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Type a decimal floating-point value")
                .default_value(initial_decimal)
        });
        let hex_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Type IEEE 754 bits as hex")
                .default_value(encoded.hex)
        });
        let binary_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Type IEEE 754 bits as binary")
                .default_value(encoded.binary)
        });

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &decimal_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing {
                    this.update_from_decimal(window, cx);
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
            &binary_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing {
                    this.update_from_binary(window, cx);
                }
            },
        ));

        Self {
            decimal_input,
            hex_input,
            binary_input,
            precision,
            endian,
            error: None,
            syncing: false,
            _subscriptions: subscriptions,
        }
    }

    fn update_from_decimal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.decimal_input.read(cx).value().to_string();
        match encode_decimal_text(&text, self.precision, self.endian) {
            Ok(encoded) => {
                self.error = None;
                self.syncing = true;
                self.hex_input
                    .update(cx, |s, cx| s.set_value(encoded.hex, window, cx));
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
        match decode_hex_text(&text, self.precision, self.endian) {
            Ok(decoded) => {
                self.error = None;
                self.syncing = true;
                self.decimal_input
                    .update(cx, |s, cx| s.set_value(decoded.decimal, window, cx));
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
        match decode_binary_text(&text, self.precision, self.endian) {
            Ok(decoded) => {
                self.error = None;
                self.syncing = true;
                self.decimal_input
                    .update(cx, |s, cx| s.set_value(decoded.decimal, window, cx));
                self.hex_input
                    .update(cx, |s, cx| s.set_value(decoded.hex, window, cx));
                self.syncing = false;
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }
}

impl Render for FloatView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mono_font = cx.theme().mono_font_family.clone();
        let mono_size = cx.theme().mono_font_size;

        let decimal_val = self.decimal_input.read(cx).value();
        let hex_val = self.hex_input.read(cx).value();
        let binary_val = self.binary_input.read(cx).value();

        let controls = h_flex()
            .gap_3()
            .items_center()
            .child(
                h_flex()
                    .gap_1()
                    .children(FloatPrecision::ALL.into_iter().map(|p| {
                        pill_toggle(
                            ("float-precision", p as usize),
                            p.label(),
                            self.precision == p,
                            cx,
                            cx.listener(move |this, _, window, cx| {
                                this.precision = p;
                                this.update_from_decimal(window, cx);
                            }),
                        )
                    })),
            )
            .child(div().w(px(1.0)).h(px(16.0)).bg(cx.theme().border))
            .child(h_flex().gap_1().children(Endian::ALL.into_iter().map(|e| {
                pill_toggle(
                    ("float-endian", e as usize),
                    e.short_label(),
                    self.endian == e,
                    cx,
                    cx.listener(move |this, _, window, cx| {
                        this.endian = e;
                        this.update_from_decimal(window, cx);
                    }),
                )
            })));

        let status_text = if let Some(err) = &self.error {
            err.clone()
        } else {
            format!(
                "{} IEEE 754 · {} bit(s) · {}",
                self.precision.label(),
                self.precision.bits(),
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
                            .child("Float Converter"),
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
                                "DECIMAL",
                                Some(
                                    Clipboard::new("copy-float-dec")
                                        .value(decimal_val)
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
                                    .child(Input::new(&self.decimal_input).appearance(false)),
                            ),
                    )
                    .child(
                        v_flex()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .child(pane_header(
                                "HEX ENCODING",
                                Some(
                                    Clipboard::new("copy-float-hex")
                                        .value(hex_val)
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
                                    .child(Input::new(&self.hex_input).appearance(false)),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_h(px(0.0))
                            .child(pane_header(
                                "BINARY ENCODING",
                                Some(
                                    Clipboard::new("copy-float-bin")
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
