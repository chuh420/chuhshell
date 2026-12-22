use std::cell::Cell;

use ui::{Look, Motion, ShadowStyle};

use crate::{dock::Edge, theme::Fonts};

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
    pub column: f32,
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
    pub cursor_stretch: bool,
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
    pub terminal: &'static [&'static str],
    pub curves: &'static [(&'static str, [f32; 4])],
    pub motion: &'static [Anim],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anim {
    pub leaf: &'static str,
    pub speed: f32,
    pub curve: &'static str,
    pub style: &'static str,
}

const fn anim(leaf: &'static str, speed: f32, curve: &'static str, style: &'static str) -> Anim {
    Anim {
        leaf,
        speed,
        curve,
        style,
    }
}

const fn off(leaf: &'static str) -> Anim {
    Anim {
        leaf,
        speed: 0.0,
        curve: "",
        style: "",
    }
}

const PLAIN_TERMINAL: &[&str] = &[
    "window_padding_width 10",
    "cursor_shape beam",
    "cursor_beam_thickness 1.5",
    "cursor_shape_unfocused hollow",
    "cursor_blink_interval 0",
    "cursor_trail 0",
    "tab_bar_style separator",
    "tab_separator \" │ \"",
];

const PLAIN_CURVES: &[(&str, [f32; 4])] = &[
    ("plainOut", [0.25, 1.0, 0.5, 1.0]),
    ("plainLinear", [0.0, 0.0, 1.0, 1.0]),
    ("plainHold", [1.0, 0.0, 1.0, 0.0]),
];

const PLAIN_MOTION: &[Anim] = &[
    anim("global", 3.0, "plainOut", ""),
    anim("windows", 2.6, "plainOut", ""),
    anim("windowsIn", 2.4, "plainOut", "gnomed"),
    anim("windowsOut", 1.6, "plainLinear", "gnomed"),
    anim("windowsMove", 2.6, "plainOut", ""),
    anim("fade", 2.0, "plainLinear", ""),
    anim("fadeIn", 0.4, "plainLinear", ""),
    anim("fadeOut", 1.6, "plainHold", ""),
    anim("fadeSwitch", 1.5, "plainLinear", ""),
    anim("border", 2.0, "plainLinear", ""),
    anim("workspaces", 2.8, "plainOut", "slidefade 15%"),
    anim("workspacesIn", 2.8, "plainOut", "slidefade 15%"),
    anim("workspacesOut", 2.8, "plainOut", "slidefade 15%"),
    anim("specialWorkspace", 2.6, "plainOut", "slidefadevert 15%"),
    anim("specialWorkspaceIn", 2.6, "plainOut", "slidefadevert 15%"),
    anim(
        "specialWorkspaceOut",
        2.0,
        "plainLinear",
        "slidefadevert 15%",
    ),
];

const PIXEL_TERMINAL: &[&str] = &[
    "window_padding_width 6",
    "cursor_shape block",
    "cursor_shape_unfocused hollow",
    "cursor_blink_interval 0.5 step-end",
    "cursor_stop_blinking_after 0",
    "cursor_trail 0",
    "tab_bar_style separator",
    "tab_separator \" // \"",
    "tab_title_template \"{index}:{title}\"",
];

const PIXEL_CURVES: &[(&str, [f32; 4])] = &[
    ("pixelOut", [0.2, 1.0, 0.3, 1.0]),
    ("pixelDrop", [0.6, 0.0, 0.2, 1.0]),
    ("pixelHold", [1.0, 0.0, 1.0, 0.0]),
    ("pixelLinear", [0.0, 0.0, 1.0, 1.0]),
];

const PIXEL_MOTION: &[Anim] = &[
    anim("global", 2.0, "pixelOut", ""),
    anim("windows", 2.0, "pixelOut", ""),
    off("windowsIn"),
    anim("windowsOut", 1.2, "pixelHold", "popin 100%"),
    anim("windowsMove", 1.6, "pixelDrop", ""),
    anim("fade", 0.6, "pixelLinear", ""),
    anim("fadeIn", 1.2, "pixelHold", ""),
    anim("fadeOut", 1.2, "pixelHold", ""),
    off("fadeSwitch"),
    off("fadeDim"),
    off("border"),
    anim("workspaces", 2.8, "pixelDrop", "slidevert"),
    anim("workspacesIn", 2.8, "pixelDrop", "slidevert"),
    anim("workspacesOut", 2.8, "pixelDrop", "slidevert"),
    anim("specialWorkspace", 2.0, "pixelOut", "slidevert"),
    anim("specialWorkspaceIn", 2.0, "pixelOut", "slidevert"),
    off("specialWorkspaceOut"),
];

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
        column: 34.0,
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
        cursor_stretch: true,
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
        terminal: &[],
        curves: &[],
        motion: &[],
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
    palette: "graphite",
    bar: BarStyle {
        height: 28.0,
        column: 36.0,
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
        cursor_stretch: true,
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
        terminal: PLAIN_TERMINAL,
        curves: PLAIN_CURVES,
        motion: PLAIN_MOTION,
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
    palette: "redline",
    bar: BarStyle {
        height: 28.0,
        column: 36.0,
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
        cursor_stretch: false,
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
        terminal: PIXEL_TERMINAL,
        curves: PIXEL_CURVES,
        motion: PIXEL_MOTION,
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
    services::compositor::track_windows(style.reveal == Reveal::Glitch);
    services::cursors::set_stretch(style.apps.cursor_stretch);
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

fn motion_style(style: &'static str, edge: Edge) -> &'static str {
    match style {
        "slidevert" if edge.vertical() => "slide",
        style => style,
    }
}

pub fn hyprland_lua(apps: &AppStyle, edge: Edge) -> String {
    let mut lua = format!(
        "return {{\n    rounding = {},\n    gaps_in = {},\n    gaps_out = {},\n    border_size = {},\n    shadow = {{ enabled = {}, range = {}, sharp = {}, color = 0x{:08x} }},\n    blur = {},\n    cursor_stretch = {},\n",
        apps.rounding,
        apps.gaps_in,
        apps.gaps_out,
        apps.border,
        apps.shadow,
        apps.shadow_range,
        apps.shadow_sharp,
        apps.shadow_color,
        apps.blur,
        apps.cursor_stretch,
    );
    if !apps.curves.is_empty() {
        lua.push_str("    curves = {\n");
        for (name, [x1, y1, x2, y2]) in apps.curves {
            let spec = format!("type = \"bezier\", points = {{ {{{x1}, {y1}}}, {{{x2}, {y2}}} }}");
            lua.push_str(&format!(
                "        {{ name = \"{name}\", spec = {{ {spec} }} }},\n"
            ));
        }
        lua.push_str("    },\n");
    }
    if !apps.motion.is_empty() {
        lua.push_str("    animations = {\n");
        for anim in apps.motion {
            if anim.curve.is_empty() {
                lua.push_str(&format!(
                    "        {{ leaf = \"{}\", enabled = false, speed = 1, bezier = \"default\" }},\n",
                    anim.leaf
                ));
                continue;
            }
            let style = match motion_style(anim.style, edge) {
                "" => String::new(),
                style => format!(", style = \"{style}\""),
            };
            lua.push_str(&format!(
                "        {{ leaf = \"{}\", enabled = true, speed = {}, bezier = \"{}\"{style} }},\n",
                anim.leaf, anim.speed, anim.curve
            ));
        }
        lua.push_str("    },\n");
    }
    lua.push_str("}\n");
    lua
}

pub fn kitty_conf(apps: &AppStyle) -> String {
    let mut conf = match apps.terminal_font {
        Some(font) => format!(
            "font_family {font}\nbold_font {font}\nitalic_font {font}\nbold_italic_font {font}\n"
        ),
        None => String::new(),
    };
    for line in apps.terminal {
        conf.push_str(line);
        conf.push('\n');
    }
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

pub fn app_files(style: &Style, edge: Edge) -> Vec<(&'static str, String)> {
    vec![
        ("hyprland.lua", hyprland_lua(&style.apps, edge)),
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
    fn curves_stay_inside_hyprland_limits() {
        for style in BUILTIN {
            for (name, points) in style.apps.curves {
                for value in points {
                    assert!((-2.0..=2.0).contains(value), "{name} {value}");
                }
            }
            for anim in style.apps.motion {
                assert!(
                    anim.curve.is_empty()
                        || style
                            .apps
                            .curves
                            .iter()
                            .any(|(name, _)| *name == anim.curve),
                    "{}",
                    anim.leaf
                );
            }
        }
    }

    #[test]
    fn app_files_render_tokens() {
        let lua = hyprland_lua(&INK.apps, Edge::Top);
        assert!(lua.contains("rounding = 14,"));
        assert!(lua.contains(
            "shadow = { enabled = true, range = 18, sharp = false, color = 0x55141414 },"
        ));
        assert!(lua.contains("blur = true,"));
        assert!(lua.contains("cursor_stretch = true,"));
        assert!(hyprland_lua(&PIXEL.apps, Edge::Top).contains("cursor_stretch = false,"));
        assert!(!lua.contains("animations"));
        let plain = hyprland_lua(&PLAIN.apps, Edge::Top);
        assert!(plain.contains(
            "{ name = \"plainOut\", spec = { type = \"bezier\", points = { {0.25, 1}, {0.5, 1} } } },"
        ));
        assert!(plain.contains(
            "{ leaf = \"workspaces\", enabled = true, speed = 2.8, bezier = \"plainOut\", style = \"slidefade 15%\" },"
        ));
        assert!(plain.contains(
            "{ leaf = \"windowsIn\", enabled = true, speed = 2.4, bezier = \"plainOut\", style = \"gnomed\" },"
        ));
        let pixel = hyprland_lua(&PIXEL.apps, Edge::Top);
        assert!(pixel.contains(
            "{ leaf = \"windowsIn\", enabled = false, speed = 1, bezier = \"default\" },"
        ));
        assert!(pixel.ends_with("    },\n}\n"));
        assert!(pixel.contains(
            "{ leaf = \"fadeOut\", enabled = true, speed = 1.2, bezier = \"pixelHold\" },"
        ));
        assert!(pixel.contains("style = \"slidevert\""));
        let side = hyprland_lua(&PIXEL.apps, Edge::Left);
        assert!(side.contains("style = \"slide\"") && !side.contains("slidevert"));
        assert_eq!(
            hyprland_lua(&PLAIN.apps, Edge::Left),
            hyprland_lua(&PLAIN.apps, Edge::Top)
        );
        assert!(kitty_conf(&PIXEL.apps).contains("cursor_blink_interval 0.5 step-end\n"));
        assert!(kitty_conf(&PLAIN.apps).contains("cursor_trail 0\n"));
        assert!(hyprland_lua(&PLAIN.apps, Edge::Top).contains("rounding = 0,"));
        assert_eq!(kitty_conf(&INK.apps), "");
        assert!(kitty_conf(&PIXEL.apps).starts_with("font_family Spleen 8x16\n"));
        assert!(kitty_conf(&PIXEL.apps).contains("font_size 12\n"));
        assert!(
            kitty_conf(&PIXEL.apps).contains("map ctrl+shift+equal change_font_size all +12\n")
        );
        assert!(!kitty_conf(&PLAIN.apps).contains("font_size"));
        assert_eq!(app_files(&PIXEL, Edge::Top).len(), 2);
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
