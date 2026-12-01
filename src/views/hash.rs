use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::progress::Progress;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, PathPromptOptions, Render,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};

use crate::core::hash::{
    CompareResult, HashAlgorithm, HashProgress, compare_hashes, format_byte_count, format_duration,
    hash_bytes, hash_file,
};
use crate::views::{pane_header, pill_toggle, status_bar, top_bar};

pub struct HashView {
    algorithm: HashAlgorithm,
    text_input: Entity<TextareaState>,
    compare_input: Entity<InputState>,
    digest: String,
    duration: Option<Duration>,
    selected_file: Option<PathBuf>,
    selected_file_size: Option<u64>,
    file_error: Option<String>,
    in_progress: bool,
    progress: Option<HashProgress>,
    cancel_flag: Option<Arc<AtomicBool>>,
    _subscriptions: Vec<Subscription>,
}

impl HashView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_text = "Hello, CrabKnife!";
        let algorithm = HashAlgorithm::Sha256;
        let started = Instant::now();
        let digest = hash_bytes(algorithm, initial_text.as_bytes());
        let duration = Some(started.elapsed());

        let text_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Type text to hash...")
                .default_value(initial_text)
        });
        let compare_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Paste expected digest to verify...")
        });

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &text_input,
            window,
            |this, _, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.selected_file = None;
                    this.selected_file_size = None;
                    this.file_error = None;
                    this.cancel_current();
                    this.hash_current_text(cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &compare_input,
            window,
            |_this, _, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));

        Self {
            algorithm,
            text_input,
            compare_input,
            digest,
            duration,
            selected_file: None,
            selected_file_size: None,
            file_error: None,
            in_progress: false,
            progress: None,
            cancel_flag: None,
            _subscriptions: subscriptions,
        }
    }

    fn cancel_current(&mut self) {
        if let Some(flag) = self.cancel_flag.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.in_progress = false;
        self.progress = None;
    }

    fn hash_current_text(&mut self, cx: &mut Context<Self>) {
        let text = self.text_input.read(cx).value().to_string();
        let started = Instant::now();
        self.digest = hash_bytes(self.algorithm, text.as_bytes());
        self.duration = Some(started.elapsed());
        self.file_error = None;
        cx.notify();
    }

    fn choose_file(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select a file to hash".into()),
        });

        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.start_file_hash(path, cx);
            });
        })
        .detach();
    }

    fn start_file_hash(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.cancel_current();
        self.selected_file_size = std::fs::metadata(&path).ok().map(|m| m.len());
        self.selected_file = Some(path.clone());
        self.file_error = None;
        self.in_progress = true;
        self.progress = Some(HashProgress {
            processed_bytes: 0,
            total_bytes: self.selected_file_size.unwrap_or(0),
        });
        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.cancel_flag = Some(cancel_flag.clone());
        let algorithm = self.algorithm;
        let started = Instant::now();
        cx.notify();

        let (tx, mut rx) = smol_or_channel();

        let bg_task = cx.background_spawn(async move {
            hash_file(&path, algorithm, &cancel_flag, |prog| {
                let _ = tx.try_send(prog);
            })
        });

        cx.spawn(async move |this, cx| {
            let progress_this = this.clone();
            let progress_task = cx.spawn(async move |cx| {
                while let Ok(prog) = rx.recv().await {
                    let ok = progress_this.update(cx, |this, cx| {
                        this.progress = Some(prog);
                        cx.notify();
                    });
                    if ok.is_err() {
                        break;
                    }
                }
            });

            let result = bg_task.await;
            drop(progress_task);

            let _ = this.update(cx, |this, cx| {
                this.in_progress = false;
                this.progress = None;
                this.cancel_flag = None;
                match result {
                    Ok(digest) => {
                        this.digest = digest;
                        this.duration = Some(started.elapsed());
                        this.file_error = None;
                    }
                    Err(error) => {
                        this.file_error = Some(error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn set_algorithm(&mut self, algorithm: HashAlgorithm, cx: &mut Context<Self>) {
        if self.algorithm == algorithm || self.in_progress {
            return;
        }
        self.algorithm = algorithm;
        if let Some(path) = self.selected_file.clone() {
            self.start_file_hash(path, cx);
        } else {
            self.hash_current_text(cx);
        }
    }
}

fn smol_or_channel() -> (
    async_channel_shim::Sender<HashProgress>,
    async_channel_shim::Receiver<HashProgress>,
) {
    async_channel_shim::bounded(4)
}

mod async_channel_shim {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};
    use std::task::Waker;

    pub struct Sender<T>(Arc<Mutex<State<T>>>);
    pub struct Receiver<T>(Arc<Mutex<State<T>>>);

    struct State<T> {
        queue: VecDeque<T>,
        cap: usize,
        closed: bool,
        waker: Option<Waker>,
    }

    pub fn bounded<T>(cap: usize) -> (Sender<T>, Receiver<T>) {
        let state = Arc::new(Mutex::new(State {
            queue: VecDeque::with_capacity(cap),
            cap,
            closed: false,
            waker: None,
        }));
        (Sender(state.clone()), Receiver(state))
    }

    impl<T> Sender<T> {
        pub fn try_send(&self, item: T) -> Result<(), T> {
            let mut state = self.0.lock().unwrap();
            if state.closed {
                return Err(item);
            }
            if state.queue.len() >= state.cap {
                state.queue.pop_front();
            }
            state.queue.push_back(item);
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
            Ok(())
        }
    }

    impl<T> Drop for Sender<T> {
        fn drop(&mut self) {
            let mut state = self.0.lock().unwrap();
            state.closed = true;
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
        }
    }

    impl<T> Receiver<T> {
        pub fn recv(&mut self) -> impl std::future::Future<Output = Result<T, ()>> + '_ {
            std::future::poll_fn(|cx| {
                let mut state = self.0.lock().unwrap();
                if let Some(item) = state.queue.pop_front() {
                    return std::task::Poll::Ready(Ok(item));
                }
                if state.closed {
                    return std::task::Poll::Ready(Err(()));
                }
                state.waker = Some(cx.waker().clone());
                std::task::Poll::Pending
            })
        }
    }
}

impl Render for HashView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mono_font = cx.theme().mono_font_family.clone();
        let mono_size = cx.theme().mono_font_size;
        let compare_val = self.compare_input.read(cx).value().to_string();
        let compare_result = compare_hashes(&self.digest, &compare_val);

        let algo_pills = h_flex()
            .gap_1()
            .children(HashAlgorithm::ALL.into_iter().map(|algo| {
                pill_toggle(
                    ("hash-algo", algo as usize),
                    algo.label(),
                    self.algorithm == algo,
                    cx,
                    cx.listener(move |this, _, _window, cx| {
                        this.set_algorithm(algo, cx);
                    }),
                )
            }));

        let compare_badge = match compare_result {
            CompareResult::Empty => div(),
            CompareResult::Match => div()
                .px_2()
                .py_0p5()
                .rounded(px(4.0))
                .text_xs()
                .font_semibold()
                .bg(cx.theme().success.opacity(0.18))
                .text_color(cx.theme().success)
                .child("Match"),
            CompareResult::Mismatch => div()
                .px_2()
                .py_0p5()
                .rounded(px(4.0))
                .text_xs()
                .font_semibold()
                .bg(cx.theme().danger.opacity(0.18))
                .text_color(cx.theme().danger)
                .child("Mismatch"),
        };

        let (status_text, is_error) = if let Some(err) = &self.file_error {
            (err.clone(), true)
        } else if let Some(prog) = self.progress {
            (
                format!(
                    "Hashing {} / {} ({:.0}%)",
                    format_byte_count(prog.processed_bytes),
                    format_byte_count(prog.total_bytes),
                    prog.fraction() * 100.0
                ),
                false,
            )
        } else if let Some(dur) = self.duration {
            (
                format!(
                    "{} · computed in {}",
                    self.algorithm.label(),
                    format_duration(dur)
                ),
                false,
            )
        } else {
            (self.algorithm.label().to_owned(), false)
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
                            .child("Hash"),
                    )
                    .child(algo_pills),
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
                            .child(pane_header("INPUT TEXT", None, cx))
                            .child(
                                div()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .p_2()
                                    .font_family(mono_font.clone())
                                    .text_size(mono_size)
                                    .child(
                                        Textarea::new(&self.text_input).appearance(false).h_full(),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .w(px(280.0))
                            .flex_shrink_0()
                            .h_full()
                            .bg(cx.theme().sidebar)
                            .child(pane_header("FILE", None, cx))
                            .child(
                                v_flex()
                                    .p_4()
                                    .gap_3()
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(
                                                Button::new("hash-choose-file")
                                                    .primary()
                                                    .small()
                                                    .label("Choose File...")
                                                    .disabled(self.in_progress)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.choose_file(cx);
                                                    })),
                                            )
                                            .when(self.in_progress, |this| {
                                                this.child(
                                                    Button::new("hash-cancel")
                                                        .danger()
                                                        .small()
                                                        .label("Cancel")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.cancel_current();
                                                            cx.notify();
                                                        })),
                                                )
                                            })
                                            .when(
                                                self.selected_file.is_some() && !self.in_progress,
                                                |this| {
                                                    this.child(
                                                        Button::new("hash-clear-file")
                                                            .ghost()
                                                            .small()
                                                            .label("Clear")
                                                            .on_click(cx.listener(
                                                                |this, _, _, cx| {
                                                                    this.selected_file = None;
                                                                    this.selected_file_size = None;
                                                                    this.hash_current_text(cx);
                                                                },
                                                            )),
                                                    )
                                                },
                                            ),
                                    )
                                    .when_some(self.selected_file.clone(), |this, path| {
                                        this.child(
                                            v_flex()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_family(mono_font.clone())
                                                        .text_color(cx.theme().foreground)
                                                        .child(path.display().to_string()),
                                                )
                                                .when_some(self.selected_file_size, |this, sz| {
                                                    this.child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child(format_byte_count(sz)),
                                                    )
                                                }),
                                        )
                                    })
                                    .when(self.selected_file.is_none(), |this| {
                                        this.child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child("No file selected. Hashing input text."),
                                        )
                                    })
                                    .when_some(self.progress, |this, prog| {
                                        this.child(
                                            Progress::new("hash-progress")
                                                .value(prog.fraction() * 100.0),
                                        )
                                    }),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(pane_header(
                        "DIGEST",
                        Some(
                            Clipboard::new("copy-hash-digest")
                                .value(self.digest.clone())
                                .into_any_element(),
                        ),
                        cx,
                    ))
                    .child(
                        div()
                            .px_4()
                            .py_3()
                            .font_family(mono_font.clone())
                            .text_size(mono_size)
                            .text_color(cx.theme().foreground)
                            .child(self.digest.clone()),
                    ),
            )
            .child(
                v_flex()
                    .child(pane_header(
                        "COMPARE",
                        Some(compare_badge.into_any_element()),
                        cx,
                    ))
                    .child(
                        div()
                            .px_4()
                            .py_2()
                            .font_family(mono_font)
                            .text_size(mono_size)
                            .child(Input::new(&self.compare_input).appearance(false)),
                    ),
            )
            .child(status_bar(status_text, is_error, cx))
    }
}
