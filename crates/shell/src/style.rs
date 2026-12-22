use std::cell::Cell;

use ui::{Look, Motion, ShadowStyle};

use crate::theme::Fonts;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspaces {
    Kanji,
    Digits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surfaces {
    Ink,
    Plain,
    Pixel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accents {
    Palette,
    Mono,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reveal {
    Grow,
    Fade,
    Rule,
    Glitch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Line,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarStyle {
    pub height: f32,
    pub top: f32,
    pub side: f32,
    pub radius: f32,
    pub border: f32,
    pub border_ink: Ink,
    pub separators: bool,
    pub workspaces: Workspaces,
    pub well: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardStyle {
    pub radius: f32,
    pub anchored_radius: f32,
    pub border: f32,
    pub border_ink: Ink,
    pub top: f64,
    pub dim: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppStyle {
    pub rounding: u32,
    pub gaps_in: u32,
    pub gaps_out: u32,
    pub border: u32,
    pub shadow: bool,
    pub shadow_range: u32,
    pub shadow_sharp: bool,
    pub shadow_color: u32,
    pub blur: bool,
    pub terminal_font: Option<&'static str>,
    pub terminal_step: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub name: &'static str,
    pub label: &'static str,
    pub look: Look,
    pub fonts: Fonts,
    pub decor: bool,
    pub palette: &'static str,
    pub bar: BarStyle,
    pub card: CardStyle,
    pub launcher_split: bool,
    pub reveal: Reveal,
    pub surfaces: Surfaces,
    pub accents: Accents,
    pub apps: AppStyle,
}

pub const INK: Style = Style {
    name: "ink",
    label: "ink",
    look: Look {
        corners: 0.35,
        corner_floor: 4.0,
        shadow: ShadowStyle::Soft,
        ripple: true,
        motion: Motion {
            speed: 1.0,
            overshoot: true,
            steps: 0,
            cascade: true,
            press: true,
        },
        antialias: true,
        pixel: 1,
        text_grid: 0.0,
        text_family: None,
        slim: false,
        chamfer: 0.0,
        uppercase: false,
    },
    fonts: Fonts {
        ui: "Adwaita Sans",
        icons: "JetBrainsMono Nerd Font Mono",
        icon_fallback: "JetBrainsMonoNL Nerd Font",
    },
    decor: true,
    palette: "gruvbox",
    bar: BarStyle {
        height: 28.0,
        top: 6.0,
        side: 10.0,
        radius: 10.0,
        border: 0.0,
        border_ink: Ink::Line,
        separators: true,
        workspaces: Workspaces::Kanji,
        well: false,
    },
    card: CardStyle {
        radius: 22.0,
        anchored_radius: 14.0,
        border: 1.0,
        border_ink: Ink::Line,
        top: 58.0,
        dim: 1.0,
    },
    launcher_split: true,
    reveal: Reveal::Grow,
    surfaces: Surfaces::Ink,
    accents: Accents::Palette,
    apps: AppStyle {
        rounding: 14,
        gaps_in: 6,
        gaps_out: 14,
        border: 2,
        shadow: true,
        shadow_range: 18,
        shadow_sharp: false,
        shadow_color: 0x5514_1414,
        blur: true,
        terminal_font: None,
        terminal_step: None,
    },
};

pub const PLAIN: Style = Style {
    name: "plain",
    label: "plain",
    look: Look {
        corners: 0.0,
        corner_floor: 0.0,
        shadow: ShadowStyle::None,
        ripple: false,
        motion: Motion {
            speed: 0.6,
            overshoot: false,
            steps: 0,
            cascade: false,
            press: false,
        },
        antialias: true,
        pixel: 1,
        text_grid: 0.0,
        text_family: None,
        slim: true,
        chamfer: 0.0,
        uppercase: false,
    },
    fonts: Fonts {
        ui: "JetBrains Mono",
        icons: "JetBrainsMono Nerd Font Mono",
        icon_fallback: "JetBrainsMonoNL Nerd Font",
    },
    decor: false,
    palette: "tokyo-night",
    bar: BarStyle {
        height: 28.0,
        top: 0.0,
        side: 0.0,
        radius: 0.0,
        border: 0.0,
        border_ink: Ink::Line,
        separators: false,
        workspaces: Workspaces::Digits,
        well: false,
    },
    card: CardStyle {
        radius: 0.0,
        anchored_radius: 0.0,
        border: 1.0,
        border_ink: Ink::Line,
        top: 50.0,
        dim: 0.5,
    },
    launcher_split: false,
    reveal: Reveal::Rule,
    surfaces: Surfaces::Plain,
    accents: Accents::Mono,
    apps: AppStyle {
        rounding: 0,
        gaps_in: 4,
        gaps_out: 8,
        border: 2,
        shadow: false,
        shadow_range: 0,
        shadow_sharp: false,
        shadow_color: 0x5514_1414,
        blur: false,
        terminal_font: None,
        terminal_step: None,
    },
};

pub const PIXEL: Style = Style {
    name: "pixel",
    label: "pixel",
    look: Look {
        corners: 1.0,
        corner_floor: 0.0,
        shadow: ShadowStyle::None,
        ripple: false,
        motion: Motion {
            speed: 1.0,
            overshoot: false,
            steps: 0,
            cascade: false,
            press: false,
        },
        antialias: false,
        pixel: 1,
        text_grid: 11.0,
        text_family: Some(crate::decor::PIXEL_FAMILY),
        slim: true,
        chamfer: 6.0,
        uppercase: true,
    },
    fonts: Fonts {
        ui: crate::decor::PIXEL_FAMILY,
        icons: crate::decor::PIXEL_FAMILY,
        icon_fallback: "JetBrainsMono Nerd Font Mono",
    },
    decor: false,
    palette: "gruvbox",
    bar: BarStyle {
        height: 28.0,
        top: 0.0,
        side: 0.0,
        radius: 0.0,
        border: 0.0,
        border_ink: Ink::Line,
        separators: false,
        workspaces: Workspaces::Digits,
        well: false,
    },
    card: CardStyle {
        radius: 0.0,
        anchored_radius: 0.0,
        border: 0.0,
        border_ink: Ink::Line,
        top: 52.0,
        dim: 1.0,
    },
    launcher_split: false,
    reveal: Reveal::Glitch,
    surfaces: Surfaces::Pixel,
    accents: Accents::Palette,
    apps: AppStyle {
        rounding: 0,
        gaps_in: 4,
        gaps_out: 10,
        border: 2,
        shadow: false,
        shadow_range: 0,
        shadow_sharp: true,
        shadow_color: 0xcc0d_0d0d,
        blur: false,
        terminal_font: Some(crate::decor::TERMINAL_FAMILY),
        terminal_step: Some(12.0),
    },
};

pub const BUILTIN: &[Style] = &[INK, PLAIN, PIXEL];

pub const DEFAULT: &str = "ink";

thread_local! {
    static CURRENT: Cell<Style> = const { Cell::new(INK) };
}

pub fn current() -> Style {
    CURRENT.with(Cell::get)
}

pub fn set_current(style: Style) -> bool {
    CURRENT.with(|cell| cell.replace(style)) != style
}

pub fn builtin(name: &str) -> Option<Style> {
    BUILTIN.iter().copied().find(|style| style.name == name)
}

pub fn names() -> Vec<&'static str> {
    BUILTIN.iter().map(|style| style.name).collect()
}

pub fn next(name: &str) -> &'static str {
    let names = names();
    let index = names.iter().position(|other| *other == name).unwrap_or(0);
    names
        .get((index + 1) % names.len().max(1))
        .copied()
        .unwrap_or(DEFAULT)
}

pub fn select_initial(saved: Option<&str>, config: &config::Config) -> bool {
    match saved.and_then(builtin) {
        Some(style) => set_current(style),
        None => select(config),
    }
}

pub fn select(config: &config::Config) -> bool {
    let name = config.theme.style.as_deref().unwrap_or(DEFAULT);
    let style = builtin(name).unwrap_or_else(|| {
        log::warn!("unknown style {name}, using {DEFAULT}");
        INK
    });
    set_current(style)
}

pub fn ink(ink: Ink) -> ui::Color {
    match ink {
        Ink::Line => crate::theme::line(),
    }
}

pub fn hyprland_lua(apps: &AppStyle) -> String {
    format!(
        "return {{\n    rounding = {},\n    gaps_in = {},\n    gaps_out = {},\n    border_size = {},\n    shadow = {{ enabled = {}, range = {}, sharp = {}, color = 0x{:08x} }},\n    blur = {},\n}}\n",
        apps.rounding,
        apps.gaps_in,
        apps.gaps_out,
        apps.border,
        apps.shadow,
        apps.shadow_range,
        apps.shadow_sharp,
        apps.shadow_color,
        apps.blur,
    )
}

pub fn kitty_conf(apps: &AppStyle) -> String {
    let mut conf = match apps.terminal_font {
        Some(font) => format!(
            "font_family {font}\nbold_font {font}\nitalic_font {font}\nbold_italic_font {font}\n"
        ),
        None => String::new(),
    };
    if let Some(step) = apps.terminal_step {
        conf.push_str(&format!("font_size {step}\n"));
        for key in ["equal", "plus", "kp_add"] {
            conf.push_str(&format!(
                "map ctrl+shift+{key} change_font_size all +{step}\n"
            ));
        }
        for key in ["minus", "kp_subtract"] {
            conf.push_str(&format!(
                "map ctrl+shift+{key} change_font_size all -{step}\n"
            ));
        }
    }
    conf
}

pub fn app_files(style: &Style) -> Vec<(&'static str, String)> {
    vec![
        ("hyprland.lua", hyprland_lua(&style.apps)),
        ("kitty.conf", kitty_conf(&style.apps)),
    ]
}

pub fn decor() -> bool {
    current().decor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_names_are_unique_and_known() {
        let names = names();
        for name in &names {
            assert_eq!(names.iter().filter(|other| *other == name).count(), 1);
            assert!(builtin(name).is_some());
        }
        assert!(builtin(DEFAULT).is_some());
        assert!(builtin("nope").is_none());
    }

    #[test]
    fn app_files_render_tokens() {
        let lua = hyprland_lua(&INK.apps);
        assert!(lua.contains("rounding = 14,"));
        assert!(lua.contains(
            "shadow = { enabled = true, range = 18, sharp = false, color = 0x55141414 },"
        ));
        assert!(lua.contains("blur = true,"));
        assert!(hyprland_lua(&PLAIN.apps).contains("rounding = 0,"));
        assert_eq!(kitty_conf(&INK.apps), "");
        assert!(kitty_conf(&PIXEL.apps).starts_with("font_family Spleen 8x16\n"));
        assert!(kitty_conf(&PIXEL.apps).contains("font_size 12\n"));
        assert!(
            kitty_conf(&PIXEL.apps).contains("map ctrl+shift+equal change_font_size all +12\n")
        );
        assert!(!kitty_conf(&PLAIN.apps).contains("font_size"));
        assert_eq!(app_files(&PIXEL).len(), 2);
    }

    #[test]
    fn config_selects_style() {
        let mut config = config::Config::default();
        assert!(!select(&config));
        assert_eq!(current().name, "ink");
        config.theme.style = Some("nope".into());
        assert!(!select(&config));
        assert_eq!(current().name, "ink");
        assert!(!select_initial(Some("nope"), &config));
        assert!(!select_initial(Some("ink"), &config));
    }
}
