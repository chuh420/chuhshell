use std::cell::Cell;

use ui::{Look, Motion, ShadowStyle};

use crate::theme::Fonts;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspaces {
    Kanji,
    Digits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reveal {
    Grow,
    Fade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Line,
    Text,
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
        },
        antialias: true,
        pixel: 1,
        text_grid: 0.0,
        text_family: None,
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
            speed: 0.7,
            overshoot: false,
            steps: 0,
        },
        antialias: true,
        pixel: 1,
        text_grid: 0.0,
        text_family: None,
    },
    fonts: Fonts {
        ui: "JetBrains Mono",
        icons: "JetBrainsMono Nerd Font Mono",
        icon_fallback: "JetBrainsMonoNL Nerd Font",
    },
    decor: false,
    palette: "tokyo-night",
    bar: BarStyle {
        height: 26.0,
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
        top: 40.0,
        dim: 0.5,
    },
    launcher_split: false,
    reveal: Reveal::Fade,
};

pub const PIXEL: Style = Style {
    name: "pixel",
    label: "pixel",
    look: Look {
        corners: 0.0,
        corner_floor: 4.0,
        shadow: ShadowStyle::Hard {
            offset: 4.0,
            alpha: 0.9,
        },
        ripple: false,
        motion: Motion {
            speed: 1.0,
            overshoot: false,
            steps: 6,
        },
        antialias: false,
        pixel: 1,
        text_grid: 16.0,
        text_family: Some(crate::decor::PIXEL_FAMILY),
    },
    fonts: Fonts {
        ui: crate::decor::PIXEL_FAMILY,
        icons: "JetBrainsMono Nerd Font Mono",
        icon_fallback: "JetBrainsMonoNL Nerd Font",
    },
    decor: false,
    palette: "gruvbox",
    bar: BarStyle {
        height: 28.0,
        top: 6.0,
        side: 10.0,
        radius: 4.0,
        border: 2.0,
        border_ink: Ink::Text,
        separators: true,
        workspaces: Workspaces::Digits,
        well: false,
    },
    card: CardStyle {
        radius: 4.0,
        anchored_radius: 4.0,
        border: 2.0,
        border_ink: Ink::Text,
        top: 58.0,
        dim: 1.0,
    },
    launcher_split: true,
    reveal: Reveal::Grow,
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
        Ink::Text => crate::theme::text(),
    }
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
