use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::{
    App, AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render,
    Styled as _, Subscription, Window, black, canvas, div, fill, point, px, size, white,
};
use qrcode::{Color, QrCode};

use crate::core::qr::{ErrorCorrection, build_qr_code, qr_png_bytes};
use crate::views::{pane_header, pill_toggle, status_bar, top_bar};

pub struct QrView {
    text_input: Entity<TextareaState>,
    error_correction: ErrorCorrection,
    code: Option<Arc<QrCode>>,
    build_error: Option<String>,
    export_status: Option<Result<String, String>>,
    _subscriptions: Vec<Subscription>,
}

impl QrView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_text = "https://example.com";
        let error_correction = ErrorCorrection::Medium;
        let (code, build_error) = build_qr_code(initial_text, error_correction);

        let text_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Type text or URL to encode as a QR code...")
                .default_value(initial_text)
        });

        let sub = cx.subscribe_in(
            &text_input,
            window,
            |this, _, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.rebuild(cx);
                }
            },
        );

        Self {
            text_input,
            error_correction,
            code: code.map(Arc::new),
            build_error,
            export_status: None,
            _subscriptions: vec![sub],
        }
    }

    fn rebuild(&mut self, cx: &mut Context<Self>) {
        let text = self.text_input.read(cx).value().to_string();
        let (code, error) = build_qr_code(&text, self.error_correction);
        self.code = code.map(Arc::new);
        self.build_error = error;
        self.export_status = None;
        cx.notify();
    }

    fn export_png(&mut self, cx: &mut Context<Self>) {
        let Some(code) = self.code.clone() else {
            return;
        };

        let dir = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let receiver = cx.prompt_for_new_path(&dir, Some("qr-code.png"));

        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut path))) = receiver.await else {
                return;
            };
            if path.extension().is_none() {
                path.set_extension("png");
            }
            let result = qr_png_bytes(&code, 12, 4)
                .and_then(|bytes| {
                    std::fs::write(&path, bytes)
                        .map_err(|error| format!("Could not save PNG: {error}"))
                })
                .map(|()| format!("Saved {}", path.display()));

            let _ = this.update(cx, |this, cx| {
                this.export_status = Some(result);
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for QrView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mono_font = cx.theme().mono_font_family.clone();
        let mono_size = cx.theme().mono_font_size;
        let byte_len = self.text_input.read(cx).value().len();

        let ec_pills = h_flex()
            .gap_1()
            .children(ErrorCorrection::ALL.into_iter().map(|ec| {
                pill_toggle(
                    ("qr-ec", ec as usize),
                    ec.short_label(),
                    self.error_correction == ec,
                    cx,
                    cx.listener(move |this, _, _window, cx| {
                        this.error_correction = ec;
                        this.rebuild(cx);
                    }),
                )
            }));

        let (status_text, is_error) = if let Some(err) = &self.build_error {
            (err.clone(), true)
        } else if let Some(Err(err)) = &self.export_status {
            (err.clone(), true)
        } else if let Some(Ok(msg)) = &self.export_status {
            (msg.clone(), false)
        } else if let Some(code) = &self.code {
            (
                format!(
                    "{byte_len} byte(s) · {}×{} modules · {} — {}",
                    code.width(),
                    code.width(),
                    self.error_correction.label(),
                    self.error_correction.description()
                ),
                false,
            )
        } else {
            ("Enter text to generate a QR code.".to_owned(), false)
        };

        let preview = if let Some(code) = self.code.clone() {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .p_6()
                .child(
                    div()
                        .size(px(300.0))
                        .rounded(px(8.0))
                        .overflow_hidden()
                        .border_1()
                        .border_color(cx.theme().border)
                        .child(
                            canvas(
                                move |_, _, _| (),
                                move |bounds: Bounds<_>, _, window: &mut Window, _cx: &mut App| {
                                    const QUIET: usize = 4;
                                    let width = code.width();
                                    let total = (width + QUIET * 2) as f32;
                                    let side = f32::from(bounds.size.width)
                                        .min(f32::from(bounds.size.height));
                                    let cell = side / total;
                                    let origin_x = f32::from(bounds.origin.x)
                                        + (f32::from(bounds.size.width) - side) * 0.5;
                                    let origin_y = f32::from(bounds.origin.y)
                                        + (f32::from(bounds.size.height) - side) * 0.5;

                                    window.paint_quad(fill(bounds, white()));

                                    for y in 0..width {
                                        for x in 0..width {
                                            if code[(x, y)] != Color::Dark {
                                                continue;
                                            }
                                            let rect = Bounds::new(
                                                point(
                                                    px(origin_x + (x + QUIET) as f32 * cell),
                                                    px(origin_y + (y + QUIET) as f32 * cell),
                                                ),
                                                size(px(cell.ceil()), px(cell.ceil())),
                                            );
                                            window.paint_quad(fill(rect, black()));
                                        }
                                    }
                                },
                            )
                            .size_full(),
                        ),
                )
        } else {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child("No QR code")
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
                            .child("QR Code"),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(ec_pills)
                            .child(div().w(px(1.0)).h(px(16.0)).bg(cx.theme().border))
                            .child(
                                Button::new("qr-export")
                                    .primary()
                                    .small()
                                    .label("Export PNG")
                                    .disabled(self.code.is_none())
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.export_png(cx);
                                    })),
                            ),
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
                            .child(pane_header("CONTENT", None, cx))
                            .child(
                                div()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .p_2()
                                    .font_family(mono_font)
                                    .text_size(mono_size)
                                    .child(
                                        Textarea::new(&self.text_input).appearance(false).h_full(),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .w(px(360.0))
                            .flex_shrink_0()
                            .h_full()
                            .bg(cx.theme().sidebar)
                            .child(pane_header("PREVIEW", None, cx))
                            .child(preview),
                    ),
            )
            .child(status_bar(status_text, is_error, cx))
    }
}
