use gpui_kit::component::input::{
    Editor, EditorState, GutterStyle, InputEvent, RangeDecoration, RangeDecorationCollection,
    RangeDecorationStyle, TextDecoration, TextDecorationCollection,
};
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::{
    App, AppContext as _, Context, Entity, HighlightStyle, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window, div, prelude::FluentBuilder as _, px, rgb,
};

use crate::core::regex::{
    MatchHighlightKind, MatchInfo, PatternTokenKind, collect_matches, compile_regex,
    compute_match_highlights, tokenize_pattern,
};
use crate::views::{pane_header, status_bar, top_bar};

pub struct RegexView {
    pattern_editor: Entity<EditorState>,
    pattern_decorations: TextDecorationCollection,
    test_editor: Entity<EditorState>,
    match_decorations: RangeDecorationCollection,
    case_insensitive: bool,
    multi_line: bool,
    dot_matches_new_line: bool,
    matches: Vec<MatchInfo>,
    error: Option<String>,
    last_dark: bool,
    sanitizing_pattern: bool,
    _subscriptions: Vec<Subscription>,
}

impl RegexView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_pattern = r"\b(\w+)@\w+\.\w+\b";
        let initial_text =
            "Send logs to dev@example.com and security@example.org.\nInvalid: dev@local";

        let pattern_editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .searchable(false)
                .soft_wrap(false)
                .placeholder("Enter a Rust regex pattern...")
                .default_value(initial_pattern)
        });
        let pattern_decorations = pattern_editor.update(cx, |state, cx| {
            state.create_decorations_collection(Vec::new(), cx)
        });

        let test_editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .placeholder("Type or paste test text...")
                .default_value(initial_text)
        });
        let match_decorations = test_editor.update(cx, |state, cx| {
            state.create_range_decorations_collection(Vec::new(), cx)
        });

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &pattern_editor,
            window,
            |this, state, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) && !this.sanitizing_pattern {
                    let raw = state.read(cx).value().to_string();
                    if raw.contains('\n') || raw.contains('\r') {
                        let single_line = raw.replace(['\r', '\n'], "");
                        this.sanitizing_pattern = true;
                        this.pattern_editor
                            .update(cx, |s, cx| s.set_value(single_line, window, cx));
                        this.sanitizing_pattern = false;
                    }
                    this.recompute(cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &test_editor,
            window,
            |this, _, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.recompute(cx);
                }
            },
        ));

        let last_dark = cx.theme().is_dark();
        let mut view = Self {
            pattern_editor,
            pattern_decorations,
            test_editor,
            match_decorations,
            case_insensitive: false,
            multi_line: true,
            dot_matches_new_line: false,
            matches: Vec::new(),
            error: None,
            last_dark,
            sanitizing_pattern: false,
            _subscriptions: subscriptions,
        };
        view.recompute(cx);
        view
    }

    fn recompute(&mut self, cx: &mut Context<Self>) {
        let pattern = self.pattern_editor.read(cx).value().to_string();
        let text = self.test_editor.read(cx).value().to_string();
        let dark_mode = cx.theme().is_dark();
        self.last_dark = dark_mode;

        self.apply_pattern_decorations(&pattern, dark_mode, cx);

        match compile_regex(
            &pattern,
            self.case_insensitive,
            self.multi_line,
            self.dot_matches_new_line,
        ) {
            Ok(regex) => {
                self.matches = collect_matches(regex.as_ref(), &text);
                self.error = None;
            }
            Err(error) => {
                self.matches.clear();
                self.error = Some(error);
            }
        }

        self.apply_match_decorations(text.len(), dark_mode, cx);
        cx.notify();
    }

    fn apply_pattern_decorations(&self, pattern: &str, dark_mode: bool, cx: &mut App) {
        let decorations = tokenize_pattern(pattern)
            .into_iter()
            .filter_map(|(range, kind)| {
                let color = pattern_token_color(kind, dark_mode)?;
                Some(TextDecoration::new(
                    range,
                    HighlightStyle {
                        color: Some(color),
                        ..Default::default()
                    },
                ))
            })
            .collect();
        self.pattern_decorations.set(decorations, cx);
    }

    fn apply_match_decorations(&self, text_len: usize, dark_mode: bool, cx: &mut App) {
        let highlights = compute_match_highlights(text_len, &self.matches);
        let range_decs = highlights
            .into_iter()
            .map(|(range, kind)| {
                let color = match kind {
                    MatchHighlightKind::Match => match_highlight_color(dark_mode),
                    MatchHighlightKind::Group(idx) => group_highlight_color(idx, dark_mode),
                };
                RangeDecoration::new(range)
                    .with_style(RangeDecorationStyle::Fill)
                    .with_color(color)
            })
            .collect();
        self.match_decorations.set(range_decs, cx);
    }
}

fn pattern_token_color(kind: PatternTokenKind, dark_mode: bool) -> Option<Hsla> {
    let hex = if dark_mode {
        match kind {
            PatternTokenKind::Literal => return None,
            PatternTokenKind::Escape | PatternTokenKind::Dot => 0x56b6c2,
            PatternTokenKind::CharClass => 0xe5c07b,
            PatternTokenKind::Group => 0xc678dd,
            PatternTokenKind::Quantifier => 0xd19a66,
            PatternTokenKind::Anchor | PatternTokenKind::Alternation => 0xe06c75,
        }
    } else {
        match kind {
            PatternTokenKind::Literal => return None,
            PatternTokenKind::Escape | PatternTokenKind::Dot => 0x0184bc,
            PatternTokenKind::CharClass => 0xc18401,
            PatternTokenKind::Group => 0xa626a4,
            PatternTokenKind::Quantifier => 0x986801,
            PatternTokenKind::Anchor | PatternTokenKind::Alternation => 0xe45649,
        }
    };
    Some(rgb(hex).into())
}

fn match_highlight_color(dark_mode: bool) -> Hsla {
    if dark_mode {
        rgb(0x3b82f6).opacity(0.28).into()
    } else {
        rgb(0xf59e0b).opacity(0.28).into()
    }
}

fn group_highlight_color(group_index: usize, dark_mode: bool) -> Hsla {
    const PALETTE: [u32; 5] = [0x3b82f6, 0xa855f7, 0x10b981, 0xf97316, 0xec4899];
    let alpha = if dark_mode { 0.36 } else { 0.28 };
    rgb(PALETTE[(group_index - 1) % PALETTE.len()])
        .opacity(alpha)
        .into()
}

fn group_badge_color(group_index: usize) -> Hsla {
    const PALETTE: [u32; 5] = [0x60a5fa, 0xc084fc, 0x34d399, 0xfb923c, 0xf472b6];
    rgb(PALETTE[(group_index - 1) % PALETTE.len()]).into()
}

impl Render for RegexView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark_mode = cx.theme().is_dark();
        if dark_mode != self.last_dark {
            self.last_dark = dark_mode;
            let pattern = self.pattern_editor.read(cx).value().to_string();
            let text_len = self.test_editor.read(cx).value().len();
            self.apply_pattern_decorations(&pattern, dark_mode, cx);
            self.apply_match_decorations(text_len, dark_mode, cx);
        }

        let mono_font = cx.theme().mono_font_family.clone();
        let mono_size = cx.theme().mono_font_size;

        // Plan A unified top pattern bar: syntax-highlighted regex input + segmented `i | m | s` pill group
        let flag_pill =
            |id: &'static str,
             label: &'static str,
             active: bool,
             on_click: Box<dyn Fn(&gpui_kit::ClickEvent, &mut Window, &mut App)>| {
                let bg = if active {
                    cx.theme().primary
                } else {
                    gpui_kit::transparent_black()
                };
                let fg = if active {
                    cx.theme().primary_foreground
                } else {
                    cx.theme().muted_foreground
                };

                div()
                    .id(id)
                    .w(px(28.0))
                    .h(px(26.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .text_xs()
                    .font_family(mono_font.clone())
                    .bg(bg)
                    .text_color(fg)
                    .when(!active, |s| {
                        s.hover(|h| h.text_color(cx.theme().foreground))
                    })
                    .on_click(move |e, w, cx| on_click(e, w, cx))
                    .child(label)
            };

        let pattern_bar = top_bar(cx)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .font_family(mono_font.clone())
                    .text_size(px(f32::from(mono_size) + 2.0))
                    .child(
                        Editor::new(&self.pattern_editor)
                            .appearance(false)
                            .gutter_style(GutterStyle::default().with_gap(px(0.0)))
                            .h(px(30.0)),
                    ),
            )
            .child(
                h_flex()
                    .flex_shrink_0()
                    .p(px(2.0))
                    .gap(px(2.0))
                    .rounded(px(8.0))
                    .bg(cx.theme().secondary)
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(flag_pill(
                        "regex-flag-i",
                        "i",
                        self.case_insensitive,
                        Box::new(cx.listener(|this, _, _, cx| {
                            this.case_insensitive = !this.case_insensitive;
                            this.recompute(cx);
                        })),
                    ))
                    .child(flag_pill(
                        "regex-flag-m",
                        "m",
                        self.multi_line,
                        Box::new(cx.listener(|this, _, _, cx| {
                            this.multi_line = !this.multi_line;
                            this.recompute(cx);
                        })),
                    ))
                    .child(flag_pill(
                        "regex-flag-s",
                        "s",
                        self.dot_matches_new_line,
                        Box::new(cx.listener(|this, _, _, cx| {
                            this.dot_matches_new_line = !this.dot_matches_new_line;
                            this.recompute(cx);
                        })),
                    )),
            );

        let matches_header = format!("MATCHES · {}", self.matches.len());

        let matches_list = if self.matches.is_empty() {
            v_flex().p_4().child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(if self.error.is_some() {
                        "Fix the regex pattern to inspect matches."
                    } else {
                        "No matches found."
                    }),
            )
        } else {
            v_flex().children(self.matches.iter().enumerate().map(|(idx, mat)| {
                let range_text = format!("{}..{}", mat.start, mat.end);
                v_flex()
                    .px_4()
                    .py_2p5()
                    .gap_1()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        h_flex()
                            .justify_between()
                            .gap_2()
                            .items_center()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .min_w(px(0.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_family(mono_font.clone())
                                            .text_color(cx.theme().muted_foreground)
                                            .child(format!("{}", idx + 1)),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_family(mono_font.clone())
                                            .text_color(cx.theme().foreground)
                                            .child(mat.text.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .flex_shrink_0()
                                    .font_family(mono_font.clone())
                                    .text_color(cx.theme().muted_foreground)
                                    .child(range_text),
                            ),
                    )
                    .children(mat.groups.iter().map(|group| {
                        h_flex()
                            .pl_4()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(mono_font.clone())
                                    .text_color(group_badge_color(group.index))
                                    .child(format!("${}", group.index)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(mono_font.clone())
                                    .text_color(cx.theme().muted_foreground)
                                    .child(group.text.clone()),
                            )
                    }))
            }))
        };

        let error_msg = self.error.clone();

        v_flex()
            .size_full()
            .child(pattern_bar)
            .child(
                h_flex()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .min_w(px(0.0))
                            .pt_2()
                            .border_r_1()
                            .border_color(cx.theme().border)
                            .font_family(mono_font.clone())
                            .text_size(mono_size)
                            .child(Editor::new(&self.test_editor).appearance(false).h_full()),
                    )
                    .child(
                        v_flex()
                            .w(px(320.0))
                            .flex_shrink_0()
                            .h_full()
                            .bg(cx.theme().sidebar)
                            .child(pane_header(matches_header, None, cx))
                            .child(
                                div()
                                    .id("regex-matches-scroll")
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .overflow_y_scroll()
                                    .child(matches_list),
                            ),
                    ),
            )
            .when_some(error_msg, |this, err| this.child(status_bar(err, true, cx)))
    }
}
