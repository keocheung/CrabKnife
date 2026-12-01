use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, div, px,
};

use crate::core::password::{PasswordOptions, generate_passwords};
use crate::views::{pane_header, status_bar, top_bar};

pub struct PasswordView {
    options: PasswordOptions,
    length: usize,
    count: usize,
    length_slider: Entity<SliderState>,
    count_slider: Entity<SliderState>,
    output: Entity<TextareaState>,
    error: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl PasswordView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let options = PasswordOptions::default();
        let length = 32_usize;
        let count = 1_usize;

        let initial_text = generate_passwords(&options, length, count)
            .map(|p| p.join("\n"))
            .unwrap_or_default();

        let length_slider = cx.new(|_| {
            SliderState::new()
                .min(1.0)
                .max(256.0)
                .step(1.0)
                .default_value(length as f32)
        });
        let count_slider = cx.new(|_| {
            SliderState::new()
                .min(1.0)
                .max(100.0)
                .step(1.0)
                .default_value(count as f32)
        });
        let output = cx.new(|cx| TextareaState::new(window, cx).default_value(initial_text));

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &length_slider,
            window,
            |this, _, event: &SliderEvent, window, cx| {
                if let SliderEvent::Change(val) = event {
                    let next = (val.start().round() as usize).clamp(1, 256);
                    if next != this.length {
                        this.length = next;
                        this.regenerate(window, cx);
                    }
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &count_slider,
            window,
            |this, _, event: &SliderEvent, window, cx| {
                if let SliderEvent::Change(val) = event {
                    let next = (val.start().round() as usize).clamp(1, 100);
                    if next != this.count {
                        this.count = next;
                        this.regenerate(window, cx);
                    }
                }
            },
        ));

        Self {
            options,
            length,
            count,
            length_slider,
            count_slider,
            output,
            error: None,
            _subscriptions: subscriptions,
        }
    }

    fn regenerate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match generate_passwords(&self.options, self.length, self.count) {
            Ok(passwords) => {
                self.error = None;
                let joined = passwords.join("\n");
                self.output
                    .update(cx, |s, cx| s.set_value(joined, window, cx));
            }
            Err(error) => {
                self.error = Some(error);
            }
        }
        cx.notify();
    }
}

impl Render for PasswordView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let output_val = self.output.read(cx).value();
        let mono_font = cx.theme().mono_font_family.clone();
        let mono_size = cx.theme().mono_font_size;

        let status_text = if let Some(err) = &self.error {
            err.clone()
        } else {
            "Random bytes come from the OS cryptographically secure RNG.".to_owned()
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
                            .child("Password Generator"),
                    )
                    .child(
                        Button::new("pwd-generate")
                            .primary()
                            .small()
                            .label("Generate")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.regenerate(window, cx);
                            })),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .child(
                        v_flex()
                            .w(px(280.0))
                            .flex_shrink_0()
                            .h_full()
                            .border_r_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().sidebar)
                            .child(pane_header("OPTIONS", None, cx))
                            .child(
                                v_flex()
                                    .p_4()
                                    .gap_5()
                                    .child(
                                        v_flex()
                                            .gap_3()
                                            .child(
                                                Checkbox::new("pwd-upper")
                                                    .label("Uppercase (A-Z)")
                                                    .checked(self.options.include_uppercase)
                                                    .on_click(cx.listener(
                                                        |this, checked: &bool, window, cx| {
                                                            this.options.include_uppercase =
                                                                *checked;
                                                            this.regenerate(window, cx);
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Checkbox::new("pwd-lower")
                                                    .label("Lowercase (a-z)")
                                                    .checked(self.options.include_lowercase)
                                                    .on_click(cx.listener(
                                                        |this, checked: &bool, window, cx| {
                                                            this.options.include_lowercase =
                                                                *checked;
                                                            this.regenerate(window, cx);
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Checkbox::new("pwd-digits")
                                                    .label("Numbers (0-9)")
                                                    .checked(self.options.include_digits)
                                                    .on_click(cx.listener(
                                                        |this, checked: &bool, window, cx| {
                                                            this.options.include_digits = *checked;
                                                            this.regenerate(window, cx);
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Checkbox::new("pwd-special")
                                                    .label("Special characters")
                                                    .checked(self.options.include_special)
                                                    .on_click(cx.listener(
                                                        |this, checked: &bool, window, cx| {
                                                            this.options.include_special = *checked;
                                                            this.regenerate(window, cx);
                                                        },
                                                    )),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child("Length"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_family(mono_font.clone())
                                                            .text_color(cx.theme().foreground)
                                                            .child(self.length.to_string()),
                                                    ),
                                            )
                                            .child(Slider::new(&self.length_slider)),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child("Count"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_family(mono_font.clone())
                                                            .text_color(cx.theme().foreground)
                                                            .child(self.count.to_string()),
                                                    ),
                                            )
                                            .child(Slider::new(&self.count_slider)),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .h_full()
                            .min_w(px(0.0))
                            .child(pane_header(
                                "GENERATED",
                                Some(
                                    Clipboard::new("copy-pwd-output")
                                        .value(output_val)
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
                                        Textarea::new(&self.output)
                                            .appearance(false)
                                            .readonly(true)
                                            .h_full(),
                                    ),
                            ),
                    ),
            )
            .child(status_bar(status_text, self.error.is_some(), cx))
    }
}
