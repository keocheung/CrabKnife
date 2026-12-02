#[cfg(target_os = "linux")]
use gpui_kit::Decorations;
use gpui_kit::assets::IconName as AssetIcon;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, Size, h_flex, v_flex};
#[cfg(not(target_os = "macos"))]
use gpui_kit::component::{StyledExt as _, TitleBar};
use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable, InteractiveElement as _,
    IntoElement, KeyBinding, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, WindowBounds, actions, div,
    prelude::FluentBuilder as _, px,
};
#[cfg(target_os = "macos")]
use gpui_kit::{Menu, MenuItem};

use crate::settings::{Settings, ThemePreference};
use crate::views::base64::Base64View;
use crate::views::float::FloatView;
use crate::views::hash::HashView;
use crate::views::hex::HexView;
use crate::views::password::PasswordView;
use crate::views::qr::QrView;
use crate::views::radix::RadixView;
use crate::views::regex::RegexView;
use crate::views::settings::SettingsView;

actions!(
    crab_knife,
    [Quit, CloseWindow, ToggleQuickSwitch, CloseQuickSwitch]
);

pub fn init_app(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());

    #[cfg(target_os = "macos")]
    let bindings = vec![
        KeyBinding::new("cmd-k", ToggleQuickSwitch, None),
        KeyBinding::new("ctrl-k", ToggleQuickSwitch, None),
        KeyBinding::new("escape", CloseQuickSwitch, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
    ];

    #[cfg(not(target_os = "macos"))]
    let bindings = vec![
        KeyBinding::new("cmd-k", ToggleQuickSwitch, None),
        KeyBinding::new("ctrl-k", ToggleQuickSwitch, None),
        KeyBinding::new("escape", CloseQuickSwitch, None),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("ctrl-w", CloseWindow, None),
    ];

    #[cfg(target_os = "macos")]
    cx.set_menus([
        Menu::new("CrabKnife").items([MenuItem::action("Quit CrabKnife", Quit)]),
        Menu::new("Window").items([MenuItem::action("Close Window", CloseWindow)]),
    ]);

    cx.bind_keys(bindings);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Regex,
    Hex,
    Base64,
    Hash,
    Radix,
    Float,
    Password,
    QrCode,
    Settings,
}

impl Tool {
    pub const NAV_TOOLS: [Self; 8] = [
        Self::Regex,
        Self::Hex,
        Self::Base64,
        Self::Hash,
        Self::Radix,
        Self::Float,
        Self::Password,
        Self::QrCode,
    ];

    pub const ALL: [Self; 9] = [
        Self::Regex,
        Self::Hex,
        Self::Base64,
        Self::Hash,
        Self::Radix,
        Self::Float,
        Self::Password,
        Self::QrCode,
        Self::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Regex => "Regex",
            Self::Hex => "Hex",
            Self::Base64 => "Base64",
            Self::Hash => "Hash",
            Self::Radix => "Radix",
            Self::Float => "Float",
            Self::Password => "Password",
            Self::QrCode => "QR Code",
            Self::Settings => "Settings",
        }
    }

    pub fn keywords(self) -> &'static str {
        match self {
            Self::Regex => "regex regular expression pattern match",
            Self::Hex => "hex hexadecimal string decode utf8 gbk",
            Self::Base64 => "base64 encode decode",
            Self::Hash => "hash checksum md5 sha1 sha256 sha512 blake3 crc32",
            Self::Radix => "radix converter decimal binary octal hex integer",
            Self::Float => "float ieee754 binary16 binary32 binary64",
            Self::Password => "password generator random",
            Self::QrCode => "qr code qrcode png",
            Self::Settings => "settings preferences font theme",
        }
    }

    pub fn icon(self) -> AssetIcon {
        match self {
            Self::Regex => AssetIcon::Regex,
            Self::Hex => AssetIcon::FileCode,
            Self::Base64 => AssetIcon::Binary,
            Self::Hash => AssetIcon::Hash,
            Self::Radix => AssetIcon::Calculator,
            Self::Float => AssetIcon::Sigma,
            Self::Password => AssetIcon::KeyRound,
            Self::QrCode => AssetIcon::QrCode,
            Self::Settings => AssetIcon::Settings,
        }
    }
}

pub struct CrabKnifeApp {
    focus_handle: FocusHandle,
    active_tool: Tool,
    quick_switch_open: bool,
    quick_switch_input: Entity<InputState>,
    regex: Entity<RegexView>,
    hex: Entity<HexView>,
    base64: Entity<Base64View>,
    hash: Entity<HashView>,
    radix: Entity<RadixView>,
    float: Entity<FloatView>,
    password: Entity<PasswordView>,
    qr: Entity<QrView>,
    settings: Entity<SettingsView>,
    _subscriptions: Vec<Subscription>,
}

impl CrabKnifeApp {
    pub fn new(settings: Settings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        settings.apply_to_theme(Some(window), cx);

        let quick_switch_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Jump to tool..."));

        let sub = cx.subscribe_in(
            &quick_switch_input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => {
                    if let Some(tool) = this.filtered_tools(cx).into_iter().next() {
                        this.select_tool(tool, window, cx);
                    }
                }
                _ => {}
            },
        );

        let bounds_sub = cx.observe_window_bounds(window, |this, window, cx| {
            this.save_window_geometry(window, cx);
        });

        let regex = cx.new(|cx| RegexView::new(window, cx));
        let hex = cx.new(|cx| HexView::new(window, cx));
        let base64 = cx.new(|cx| Base64View::new(window, cx));
        let hash = cx.new(|cx| HashView::new(window, cx));
        let radix = cx.new(|cx| RadixView::new(window, cx));
        let float = cx.new(|cx| FloatView::new(window, cx));
        let password = cx.new(|cx| PasswordView::new(window, cx));
        let qr = cx.new(|cx| QrView::new(window, cx));
        let settings_view = cx.new(|cx| SettingsView::new(settings, window, cx));

        Self {
            focus_handle: cx.focus_handle(),
            active_tool: Tool::Regex,
            quick_switch_open: false,
            quick_switch_input,
            regex,
            hex,
            base64,
            hash,
            radix,
            float,
            password,
            qr,
            settings: settings_view,
            _subscriptions: vec![sub, bounds_sub],
        }
    }

    pub fn save_window_geometry(&self, window: &Window, cx: &mut Context<Self>) {
        let bounds = match window.window_bounds() {
            WindowBounds::Windowed(bounds) | WindowBounds::Maximized(bounds) => bounds,
            WindowBounds::Fullscreen(_) => return,
        };
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if !width.is_finite() || !height.is_finite() || width < 100.0 || height < 100.0 {
            return;
        }
        let x = f32::from(bounds.origin.x);
        let y = f32::from(bounds.origin.y);
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        let display_id = window.display(cx).map(|display| u64::from(display.id()));
        self.settings.update(cx, |s, _| {
            s.update_window_geometry(display_id, [x, y], [width, height]);
        });
    }

    fn filtered_tools(&self, cx: &App) -> Vec<Tool> {
        let query = self
            .quick_switch_input
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        if query.is_empty() {
            return Tool::ALL.to_vec();
        }
        Tool::ALL
            .into_iter()
            .filter(|tool| {
                tool.label().to_lowercase().contains(&query) || tool.keywords().contains(&query)
            })
            .collect()
    }

    fn open_quick_switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quick_switch_open = true;
        self.quick_switch_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        let focus = self.quick_switch_input.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        cx.notify();
    }

    fn close_quick_switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quick_switch_open {
            self.quick_switch_open = false;
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    fn select_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        self.active_tool = tool;
        self.quick_switch_open = false;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = if cx.theme().is_dark() {
            ThemePreference::Light
        } else {
            ThemePreference::Dark
        };
        self.settings
            .update(cx, |s, cx| s.set_theme(next, window, cx));
        cx.notify();
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_dark = cx.theme().is_dark();

        v_flex()
            .w(px(196.0))
            .flex_shrink_0()
            .h_full()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .child(
                // Space for macOS traffic lights + Quick-search pill (`Search... ⌘K`)
                div()
                    .px_3()
                    .when(cfg!(target_os = "macos"), |this| this.pt(px(42.0)).pb_3())
                    .when(!cfg!(target_os = "macos"), |this| this.py(px(9.0)))
                    .child(
                        h_flex()
                            .id("quick-switch-trigger")
                            .w_full()
                            .h(px(30.0))
                            .px_2p5()
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().background.opacity(0.6))
                            .items_center()
                            .justify_between()
                            .hover(|s| s.bg(cx.theme().secondary))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_quick_switch(window, cx);
                            }))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Icon::new(AssetIcon::Search)
                                            .with_size(Size::XSmall)
                                            .text_color(cx.theme().muted_foreground),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("Search..."),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(if cfg!(target_os = "macos") {
                                        "⌘K"
                                    } else {
                                        "Ctrl+K"
                                    }),
                            ),
                    ),
            )
            .child(
                // 8 flat tool items
                v_flex().flex_1().px_2().py_1().gap_0p5().children(
                    Tool::NAV_TOOLS.into_iter().map(|tool| {
                        let active = self.active_tool == tool;
                        h_flex()
                            .id(("nav-tool", tool as usize))
                            .w_full()
                            .h(px(32.0))
                            .px_2p5()
                            .gap_2p5()
                            .rounded(px(6.0))
                            .items_center()
                            .relative()
                            .when(active, |s| {
                                s.bg(cx.theme().sidebar_accent)
                                    .text_color(cx.theme().sidebar_accent_foreground)
                            })
                            .when(!active, |s| {
                                s.text_color(cx.theme().muted_foreground).hover(|h| {
                                    h.bg(cx.theme().sidebar_accent.opacity(0.5))
                                        .text_color(cx.theme().foreground)
                                })
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select_tool(tool, window, cx);
                            }))
                            .when(active, |s| {
                                s.child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .top(px(6.0))
                                        .bottom(px(6.0))
                                        .w(px(2.5))
                                        .rounded_full()
                                        .bg(cx.theme().primary),
                                )
                            })
                            .child(Icon::new(tool.icon()).with_size(Size::Small))
                            .child(div().text_sm().child(tool.label()))
                    }),
                ),
            )
            .child(
                // Bottom utility icon row: Settings + Theme Toggle
                h_flex()
                    .h(px(40.0))
                    .px_3()
                    .items_center()
                    .justify_between()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(
                        div()
                            .id("sidebar-settings-btn")
                            .p_1p5()
                            .rounded(px(6.0))
                            .when(self.active_tool == Tool::Settings, |s| {
                                s.bg(cx.theme().sidebar_accent)
                                    .text_color(cx.theme().foreground)
                            })
                            .when(self.active_tool != Tool::Settings, |s| {
                                s.text_color(cx.theme().muted_foreground).hover(|h| {
                                    h.bg(cx.theme().sidebar_accent.opacity(0.6))
                                        .text_color(cx.theme().foreground)
                                })
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.select_tool(Tool::Settings, window, cx);
                            }))
                            .child(Icon::new(AssetIcon::Settings).with_size(Size::Small)),
                    )
                    .child(
                        div()
                            .id("sidebar-theme-btn")
                            .p_1p5()
                            .rounded(px(6.0))
                            .text_color(cx.theme().muted_foreground)
                            .hover(|h| {
                                h.bg(cx.theme().sidebar_accent.opacity(0.6))
                                    .text_color(cx.theme().foreground)
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_theme(window, cx);
                            }))
                            .child(
                                Icon::new(if is_dark {
                                    AssetIcon::Sun
                                } else {
                                    AssetIcon::Moon
                                })
                                .with_size(Size::Small),
                            ),
                    ),
            )
    }

    #[cfg(not(target_os = "macos"))]
    fn render_title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        TitleBar::new()
            .bg(cx.theme().sidebar)
            .border_color(cx.theme().border)
            .on_close_window(cx.listener(|this, _, window, cx| {
                this.save_window_geometry(window, cx);
                window.remove_window();
            }))
            .child(
                h_flex()
                    .h_full()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child("CrabKnife"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("·"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.active_tool.label()),
                    ),
            )
    }

    fn render_quick_switch_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tools = self.filtered_tools(cx);

        div()
            .id("quick-switch-backdrop")
            .absolute()
            .inset_0()
            .bg(gpui_kit::black().opacity(0.45))
            .flex()
            .justify_center()
            .pt(px(80.0))
            .on_click(cx.listener(|this, _, window, cx| {
                this.close_quick_switch(window, cx);
            }))
            .child(
                v_flex()
                    .id("quick-switch-dialog")
                    .w(px(420.0))
                    .max_h(px(380.0))
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().popover)
                    .overflow_hidden()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .px_3()
                            .h(px(42.0))
                            .gap_2()
                            .items_center()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .child(
                                Icon::new(AssetIcon::Search)
                                    .with_size(Size::Small)
                                    .text_color(cx.theme().muted_foreground),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .child(Input::new(&self.quick_switch_input).appearance(false)),
                            ),
                    )
                    .child(
                        v_flex()
                            .p_1p5()
                            .gap_0p5()
                            .children(tools.into_iter().map(|tool| {
                                let label: SharedString = tool.label().into();
                                h_flex()
                                    .id(("qs-item", tool as usize))
                                    .px_2p5()
                                    .h(px(34.0))
                                    .gap_2p5()
                                    .rounded(px(6.0))
                                    .items_center()
                                    .text_color(cx.theme().foreground)
                                    .hover(|s| s.bg(cx.theme().accent))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.select_tool(tool, window, cx);
                                    }))
                                    .child(
                                        Icon::new(tool.icon())
                                            .with_size(Size::Small)
                                            .text_color(cx.theme().muted_foreground),
                                    )
                                    .child(div().text_sm().child(label))
                            })),
                    ),
            )
    }
}

impl Focusable for CrabKnifeApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

#[cfg(not(target_os = "macos"))]
fn should_render_title_bar(_window: &Window) -> bool {
    #[cfg(target_os = "linux")]
    {
        matches!(_window.window_decorations(), Decorations::Client { .. })
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

impl Render for CrabKnifeApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(not(target_os = "macos"))]
        let show_title_bar = should_render_title_bar(window);
        #[cfg(target_os = "macos")]
        let _ = window;

        let content = match self.active_tool {
            Tool::Regex => self.regex.clone().into_any_element(),
            Tool::Hex => self.hex.clone().into_any_element(),
            Tool::Base64 => self.base64.clone().into_any_element(),
            Tool::Hash => self.hash.clone().into_any_element(),
            Tool::Radix => self.radix.clone().into_any_element(),
            Tool::Float => self.float.clone().into_any_element(),
            Tool::Password => self.password.clone().into_any_element(),
            Tool::QrCode => self.qr.clone().into_any_element(),
            Tool::Settings => self.settings.clone().into_any_element(),
        };

        let root = v_flex()
            .id("crab-knife-root")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &ToggleQuickSwitch, window, cx| {
                if this.quick_switch_open {
                    this.close_quick_switch(window, cx);
                } else {
                    this.open_quick_switch(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CloseQuickSwitch, window, cx| {
                this.close_quick_switch(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseWindow, window, cx| {
                this.save_window_geometry(window, cx);
                window.remove_window();
            }))
            .size_full()
            .relative()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .text_size(cx.theme().font_size);

        #[cfg(not(target_os = "macos"))]
        let root = root.when(show_title_bar, |this| this.child(self.render_title_bar(cx)));

        root.child(
            h_flex()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .child(self.render_sidebar(cx))
                .child(div().flex_1().h_full().min_w(px(0.0)).child(content)),
        )
        .when(self.quick_switch_open, |this| {
            this.child(self.render_quick_switch_overlay(cx))
        })
    }
}
