#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod settings;
mod views;

use std::borrow::Cow;

use gpui_kit::{
    AppContext as _, AssetSource, Bounds, Result, SharedString, TitlebarOptions, WindowBounds,
    WindowOptions, point, px, size,
};

use app::CrabKnifeApp;
use settings::Settings;

gpui_kit::assets::icon_assets!(
    ExtraIcons,
    [
        Regex, FileCode, Binary, Hash, Calculator, Sigma, KeyRound, QrCode
    ]
);

struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = ExtraIcons.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = gpui_kit::assets::Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

fn main() {
    let settings = Settings::load();

    gpui_kit::application()
        .with_assets(AppAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            app::bind_keys(cx);

            let width = settings.window_size().map(|s| s[0]).unwrap_or(1140.0);
            let height = settings.window_size().map(|s| s[1]).unwrap_or(720.0);

            let window_bounds = if let Some([x, y]) = settings.window_position() {
                WindowBounds::Windowed(Bounds::new(
                    point(px(x), px(y)),
                    size(px(width), px(height)),
                ))
            } else {
                WindowBounds::centered(None, size(px(width), px(height)), cx)
            };

            let options = WindowOptions {
                window_bounds: Some(window_bounds),
                window_min_size: Some(size(px(900.0), px(600.0))),
                titlebar: Some(TitlebarOptions {
                    title: None,
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(14.0), px(14.0))),
                }),
                ..Default::default()
            };

            let initial_settings = settings.clone();
            let (_window_handle, app_entity) = gpui_kit::open_window(options, cx, |window, cx| {
                let entity = cx.new(|cx| CrabKnifeApp::new(initial_settings, window, cx));
                let entity_for_close = entity.clone();
                window.on_window_should_close(cx, move |window, cx| {
                    entity_for_close.read(cx).save_window_geometry(window, cx);
                    true
                });
                entity
            })
            .expect("failed to open CrabKnife window");

            let _ = app_entity;
            cx.activate(true);
        });
}
