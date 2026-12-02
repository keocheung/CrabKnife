use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, SharedString, Window, px, rgb};
use toml_edit::{DocumentMut, value};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePreference {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        match key {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub theme: ThemePreference,
    pub ui_font: Option<String>,
    pub editor_font: Option<String>,
    pub ui_font_size: f32,
    pub editor_font_size: f32,
    pub window_display_id: Option<u64>,
    pub window_x: Option<f32>,
    pub window_y: Option<f32>,
    pub window_width: Option<f32>,
    pub window_height: Option<f32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            ui_font: None,
            editor_font: None,
            ui_font_size: 14.0,
            editor_font_size: 14.0,
            window_display_id: None,
            window_x: None,
            window_y: None,
            window_width: None,
            window_height: None,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let mut settings = Self::default();
        let Some(contents) = load_config_string() else {
            return settings;
        };
        let Ok(config) = contents.parse::<DocumentMut>() else {
            return settings;
        };

        if let Some(theme) = config
            .get("theme")
            .and_then(|v| v.as_str())
            .and_then(ThemePreference::from_key)
        {
            settings.theme = theme;
        }
        if let Some(name) = config
            .get("ui_system_font")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
        {
            settings.ui_font = Some(name.to_owned());
        }
        if let Some(name) = config
            .get("editor_system_font")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
        {
            settings.editor_font = Some(name.to_owned());
        }
        if let Some(size) = load_font_size(&config, "ui_font_size") {
            settings.ui_font_size = size;
        }
        if let Some(size) = load_font_size(&config, "editor_font_size") {
            settings.editor_font_size = size;
        }
        settings.window_display_id = load_u64(&config, "window_display_id");
        settings.window_x = load_f32(&config, "window_x");
        settings.window_y = load_f32(&config, "window_y");
        settings.window_width = load_f32(&config, "window_width");
        settings.window_height = load_f32(&config, "window_height");

        settings
    }

    pub fn save(&self) {
        let mut config = DocumentMut::new();
        config["theme"] = value(self.theme.key());
        if let Some(font) = &self.ui_font {
            config["ui_system_font"] = value(font.clone());
        }
        if let Some(font) = &self.editor_font {
            config["editor_system_font"] = value(font.clone());
        }
        config["ui_font_size"] = value(self.ui_font_size as f64);
        config["editor_font_size"] = value(self.editor_font_size as f64);
        if let Some(display_id) = self.window_display_id {
            if let Ok(display_id) = i64::try_from(display_id) {
                config["window_display_id"] = value(display_id);
            }
        }
        if let Some(x) = self.window_x {
            config["window_x"] = value(x as f64);
        }
        if let Some(y) = self.window_y {
            config["window_y"] = value(y as f64);
        }
        if let Some(w) = self.window_width {
            config["window_width"] = value(w as f64);
        }
        if let Some(h) = self.window_height {
            config["window_height"] = value(h as f64);
        }

        save_config_string(&config.to_string());
    }

    pub fn window_display_id(&self) -> Option<u64> {
        self.window_display_id
    }

    pub fn window_position(&self) -> Option<[f32; 2]> {
        Some([self.window_x?, self.window_y?])
    }

    pub fn window_size(&self) -> Option<[f32; 2]> {
        Some([self.window_width?, self.window_height?])
    }

    pub fn set_window_geometry(&mut self, display_id: Option<u64>, pos: [f32; 2], size: [f32; 2]) {
        self.window_display_id = display_id;
        self.window_x = Some(pos[0]);
        self.window_y = Some(pos[1]);
        self.window_width = Some(size[0]);
        self.window_height = Some(size[1]);
    }

    pub fn apply_to_theme(&self, window: Option<&mut Window>, cx: &mut App) {
        match self.theme {
            ThemePreference::System => Theme::sync_system_appearance(window, cx),
            ThemePreference::Light => Theme::change(ThemeMode::Light, window, cx),
            ThemePreference::Dark => Theme::change(ThemeMode::Dark, window, cx),
        }

        let ui_font = self.ui_font.clone();
        let editor_font = self.editor_font.clone();
        let ui_size = self.ui_font_size;
        let editor_size = self.editor_font_size;

        Theme::update(cx, |theme| {
            theme.font_size = px(ui_size);
            theme.mono_font_size = px(editor_size);
            if let Some(font) = ui_font {
                theme.font_family = SharedString::from(font);
            }
            if let Some(font) = editor_font {
                theme.mono_font_family = SharedString::from(font);
            }

            if theme.is_dark() {
                theme.colors.sidebar = rgb(0x0f0f12).into();
                theme.colors.background = rgb(0x141417).into();
                theme.colors.secondary = rgb(0x202026).into();
                theme.colors.sidebar_accent = rgb(0x222228).into();
                theme.colors.sidebar_accent_foreground = rgb(0xf4f4f6).into();
                theme.colors.border = rgb(0x232329).into();
                theme.colors.muted_foreground = rgb(0x8b8b96).into();
                theme.colors.primary = rgb(0x5b82c4).into();
                theme.colors.primary_foreground = rgb(0xffffff).into();
                theme.colors.title_bar = rgb(0x0f0f12).into();
                theme.colors.title_bar_border = rgb(0x232329).into();
            }

            let bg = theme.colors.background;
            let highlight = Arc::make_mut(&mut theme.highlight_theme);
            highlight.style.editor_background = Some(bg);
            highlight.style.editor_gutter_background = Some(bg);
            highlight.style.editor_active_line = Some(gpui_kit::transparent_black());
        });
    }
}

fn config_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|path| path.join("CrabKnife").join("config.toml"))
    }

    #[cfg(target_os = "linux")]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .map(|path| path.join(".config"))
            })
            .map(|path| path.join("CrabKnife").join("config.toml"))
    }

    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(PathBuf::from).map(|path| {
            path.join("Library")
                .join("Application Support")
                .join("CrabKnife")
                .join("config.toml")
        })
    }
}

fn load_config_string() -> Option<String> {
    let path = config_path()?;
    std::fs::read_to_string(path).ok()
}

fn save_config_string(contents: &str) {
    let Some(path) = config_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, contents);
}

fn load_u64(config: &DocumentMut, key: &str) -> Option<u64> {
    let value = config.get(key)?.as_integer()?;
    u64::try_from(value).ok()
}

fn load_f32(config: &DocumentMut, key: &str) -> Option<f32> {
    let value = config.get(key)?;
    Some(
        value
            .as_float()
            .or_else(|| value.as_integer().map(|v| v as f64))? as f32,
    )
}

fn load_font_size(config: &DocumentMut, key: &str) -> Option<f32> {
    let size = load_f32(config, key)?;
    (11.0..=24.0).contains(&size).then_some(size)
}
