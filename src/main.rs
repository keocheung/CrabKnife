#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod settings;
mod views;

use std::borrow::Cow;

use gpui_kit::{
    App, AppContext as _, AssetSource, Bounds, Result, SharedString, TitlebarOptions, WindowBounds,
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

fn open_main_window(cx: &mut App) {
    let settings = Settings::load();

    let width = settings
        .window_size()
        .map(|s| s[0].max(900.0))
        .unwrap_or(1140.0);
    let height = settings
        .window_size()
        .map(|s| s[1].max(600.0))
        .unwrap_or(720.0);

    let saved_display = settings.window_display_id().and_then(|saved_id| {
        cx.displays()
            .into_iter()
            .find(|display| u64::from(display.id()) == saved_id)
    });

    let (display_id, window_bounds) = match (settings.window_position(), saved_display) {
        (Some([x, y]), Some(display)) => (
            Some(display.id()),
            WindowBounds::Windowed(Bounds::new(
                point(px(x), px(y)),
                size(px(width), px(height)),
            )),
        ),
        (Some([x, y]), None) if settings.window_display_id().is_none() => (
            None,
            WindowBounds::Windowed(Bounds::new(
                point(px(x), px(y)),
                size(px(width), px(height)),
            )),
        ),
        _ => (
            None,
            WindowBounds::centered(None, size(px(width), px(height)), cx),
        ),
    };

    let options = WindowOptions {
        window_bounds: Some(window_bounds),
        display_id,
        window_min_size: Some(size(px(900.0), px(600.0))),
        titlebar: Some(TitlebarOptions {
            title: Some("CrabKnife".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(14.0), px(14.0))),
        }),
        ..Default::default()
    };

    let (_window_handle, app_entity) = gpui_kit::open_window(options, cx, |window, cx| {
        let entity = cx.new(|cx| CrabKnifeApp::new(settings, window, cx));
        let entity_for_close = entity.clone();
        window.on_window_should_close(cx, move |window, cx| {
            entity_for_close.update(cx, |app, cx| {
                app.save_window_geometry(window, cx);
            });
            true
        });
        entity
    })
    .expect("failed to open CrabKnife window");

    let _ = app_entity;
}

fn main() {
    let app = gpui_kit::application().with_assets(AppAssets);
    app.on_reopen(|cx| {
        if let Some(handle) = cx.windows().into_iter().next() {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
        } else {
            open_main_window(cx);
        }
        cx.activate(true);
    });

    app.run(|cx| {
        gpui_kit::init(cx);
        app::init_app(cx);
        open_main_window(cx);
        cx.activate(true);
    });
}
