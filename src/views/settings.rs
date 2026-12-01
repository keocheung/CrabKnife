use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::settings::{Settings, ThemePreference};
use crate::views::{pill_toggle, top_bar};

pub struct SettingsView {
    settings: Settings,
    ui_size_slider: Entity<SliderState>,
    editor_size_slider: Entity<SliderState>,
    ui_font_input: Entity<InputState>,
    editor_font_input: Entity<InputState>,
    system_fonts: Vec<String>,
    _subscriptions: Vec<Subscription>,
}

impl SettingsView {
    pub fn new(settings: Settings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut system_fonts: Vec<String> = cx
            .text_system()
            .all_font_names()
            .into_iter()
            .filter(|name| !name.starts_with('.'))
            .collect();
        system_fonts.sort();
        system_fonts.dedup();

        let ui_size_slider = cx.new(|_| {
            SliderState::new()
                .min(11.0)
                .max(22.0)
                .step(1.0)
                .default_value(settings.ui_font_size)
        });
        let editor_size_slider = cx.new(|_| {
            SliderState::new()
                .min(11.0)
                .max(22.0)
                .step(1.0)
                .default_value(settings.editor_font_size)
        });
        let ui_font_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("System default (e.g. Inter, SF Pro)")
                .default_value(settings.ui_font.clone().unwrap_or_default())
        });
        let editor_font_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("System monospace (e.g. JetBrains Mono, Menlo)")
                .default_value(settings.editor_font.clone().unwrap_or_default())
        });

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &ui_size_slider,
            window,
            |this, _, event: &SliderEvent, window, cx| {
                if let SliderEvent::Change(val) = event {
                    let size = val.start().round().clamp(11.0, 22.0);
                    if (size - this.settings.ui_font_size).abs() > f32::EPSILON {
                        this.settings.ui_font_size = size;
                        this.apply_and_save(window, cx);
                    }
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &editor_size_slider,
            window,
            |this, _, event: &SliderEvent, window, cx| {
                if let SliderEvent::Change(val) = event {
                    let size = val.start().round().clamp(11.0, 22.0);
                    if (size - this.settings.editor_font_size).abs() > f32::EPSILON {
                        this.settings.editor_font_size = size;
                        this.apply_and_save(window, cx);
                    }
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &ui_font_input,
            window,
            |this, state, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                    let val = state.read(cx).value().trim().to_owned();
                    this.settings.ui_font = if val.is_empty() { None } else { Some(val) };
                    this.apply_and_save(window, cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &editor_font_input,
            window,
            |this, state, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                    let val = state.read(cx).value().trim().to_owned();
                    this.settings.editor_font = if val.is_empty() { None } else { Some(val) };
                    this.apply_and_save(window, cx);
                }
            },
        ));

        Self {
            settings,
            ui_size_slider,
            editor_size_slider,
            ui_font_input,
            editor_font_input,
            system_fonts,
            _subscriptions: subscriptions,
        }
    }

    pub fn update_window_geometry(
        &mut self,
        display_id: Option<u64>,
        pos: [f32; 2],
        size: [f32; 2],
    ) {
        let same_display = self.settings.window_display_id() == display_id;
        let same_pos = self
            .settings
            .window_position()
            .is_some_and(|p| (p[0] - pos[0]).abs() < 0.5 && (p[1] - pos[1]).abs() < 0.5);
        let same_size = self
            .settings
            .window_size()
            .is_some_and(|s| (s[0] - size[0]).abs() < 0.5 && (s[1] - size[1]).abs() < 0.5);
        if same_display && same_pos && same_size {
            return;
        }
        self.settings.set_window_geometry(display_id, pos, size);
        self.settings.save();
    }

    pub fn set_theme(
        &mut self,
        pref: ThemePreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings.theme = pref;
        self.apply_and_save(window, cx);
    }

    fn apply_and_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.apply_to_theme(Some(window), cx);
        self.settings.save();
        cx.notify();
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mono_font = cx.theme().mono_font_family.clone();

        let theme_pills = h_flex()
            .gap_1()
            .children(ThemePreference::ALL.into_iter().map(|pref| {
                pill_toggle(
                    ("settings-theme", pref as usize),
                    pref.label(),
                    self.settings.theme == pref,
                    cx,
                    cx.listener(move |this, _, window, cx| {
                        this.set_theme(pref, window, cx);
                    }),
                )
            }));

        let quick_mono_fonts: Vec<String> = [
            "JetBrains Mono",
            "Fira Code",
            "SF Mono",
            "Menlo",
            "Cascadia Code",
            "Consolas",
        ]
        .into_iter()
        .filter(|name| self.system_fonts.iter().any(|f| f == name))
        .map(str::to_owned)
        .collect();

        v_flex()
            .size_full()
            .child(
                top_bar(cx).child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .child("Settings"),
                ),
            )
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .child(
                        v_flex()
                            .max_w(px(640.0))
                            .p_6()
                            .gap_6()
                            .child(
                                // Appearance / Theme
                                v_flex()
                                    .gap_3()
                                    .pb_6()
                                    .border_b_1()
                                    .border_color(cx.theme().border)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("APPEARANCE"),
                                    )
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(cx.theme().foreground)
                                                    .child("Theme"),
                                            )
                                            .child(theme_pills),
                                    ),
                            )
                            .child(
                                // Typography
                                v_flex()
                                    .gap_4()
                                    .pb_6()
                                    .border_b_1()
                                    .border_color(cx.theme().border)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("TYPOGRAPHY"),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(cx.theme().foreground)
                                                            .child("UI Font Family"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child("Press Enter to apply"),
                                                    ),
                                            )
                                            .child(Input::new(&self.ui_font_input)),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(cx.theme().foreground)
                                                            .child("UI Font Size"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_family(mono_font.clone())
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child(format!(
                                                                "{:.0} px",
                                                                self.settings.ui_font_size
                                                            )),
                                                    ),
                                            )
                                            .child(Slider::new(&self.ui_size_slider)),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(cx.theme().foreground)
                                                            .child("Editor Font Family"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child("Press Enter to apply"),
                                                    ),
                                            )
                                            .child(Input::new(&self.editor_font_input))
                                            .when(!quick_mono_fonts.is_empty(), |this| {
                                                this.child(h_flex().gap_1().flex_wrap().children(
                                                    quick_mono_fonts.into_iter().enumerate().map(
                                                        |(idx, font_name)| {
                                                            let active = self
                                                                .settings
                                                                .editor_font
                                                                .as_deref()
                                                                == Some(font_name.as_str());
                                                            let name_for_click = font_name.clone();
                                                            pill_toggle(
                                                                ("quick-mono", idx),
                                                                font_name,
                                                                active,
                                                                cx,
                                                                cx.listener(
                                                                    move |this, _, window, cx| {
                                                                        this.settings.editor_font =
                                                                            Some(
                                                                                name_for_click
                                                                                    .clone(),
                                                                            );
                                                                        this.editor_font_input
                                                                            .update(cx, |s, cx| {
                                                                                s.set_value(
                                                                                    name_for_click
                                                                                        .clone(),
                                                                                    window,
                                                                                    cx,
                                                                                );
                                                                            });
                                                                        this.apply_and_save(
                                                                            window, cx,
                                                                        );
                                                                    },
                                                                ),
                                                            )
                                                        },
                                                    ),
                                                ))
                                            }),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(cx.theme().foreground)
                                                            .child("Editor Font Size"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_family(mono_font.clone())
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child(format!(
                                                                "{:.0} px",
                                                                self.settings.editor_font_size
                                                            )),
                                                    ),
                                            )
                                            .child(Slider::new(&self.editor_size_slider)),
                                    )
                                    .child(
                                        h_flex().justify_end().child(
                                            Button::new("settings-reset-fonts")
                                                .ghost()
                                                .small()
                                                .label("Reset Fonts")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.settings.ui_font = None;
                                                    this.settings.editor_font = None;
                                                    this.settings.ui_font_size = 14.0;
                                                    this.settings.editor_font_size = 14.0;
                                                    this.ui_font_input.update(cx, |s, cx| {
                                                        s.set_value("", window, cx)
                                                    });
                                                    this.editor_font_input.update(cx, |s, cx| {
                                                        s.set_value("", window, cx)
                                                    });
                                                    this.apply_and_save(window, cx);
                                                })),
                                        ),
                                    ),
                            )
                            .child(
                                // About
                                v_flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("ABOUT"),
                                    )
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(cx.theme().foreground)
                                                    .child("CrabKnife"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_family(mono_font)
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(format!(
                                                        "v{}",
                                                        env!("CARGO_PKG_VERSION")
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("settings-github-link")
                                            .text_xs()
                                            .text_color(cx.theme().link)
                                            .cursor_pointer()
                                            .on_click(|_, _, cx| {
                                                cx.open_url(
                                                    "https://github.com/keocheung/CrabKnife",
                                                );
                                            })
                                            .child("https://github.com/keocheung/CrabKnife"),
                                    ),
                            ),
                    ),
            )
    }
}
