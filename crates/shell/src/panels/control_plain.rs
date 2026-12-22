use platform::MouseButton;
use ui::{
    Color, Node, NodeId, Paint, RectPaint, Span, TextEngine, TextSpec, Tree, Weight,
    anim::Millis,
    input::{AreaId, Buttons, Input, InputEvent, MouseArea},
    layout::center,
    widgets::Label,
};

use super::{PanelAction, PanelData, TooltipSpot, VpnAction};
use crate::{theme, vpnctl::VpnState};

pub const WIDTH: f64 = 520.0;
pub const HEIGHT: f64 = 550.0;

const HEADER: f32 = 44.0;
const FOOTER: f32 = 50.0;
const PAD: f32 = 16.0;
const GAP: f32 = 8.0;
const SECTION: f32 = 16.0;
const TILE: f32 = 76.0;
const TILE_PAD: f32 = 12.0;
const LEVEL: f32 = 36.0;
const KNOB: f32 = 12.0;
const MEDIA: f32 = 64.0;
const ART: f32 = 46.0;
const STATS: f32 = 52.0;
const BUTTON: f32 = 36.0;
const TEXT: f32 = 13.0;
const SMALL: f32 = 11.0;
const ICON: f32 = 17.0;
const DOT: f32 = 5.0;

fn spec(text: &str, family: &str, size: f32, color: Color) -> TextSpec {
    TextSpec::plain(text, family, size, color)
}

fn strong(text: &str, color: Color) -> TextSpec {
    let mut spec = spec(text, theme::font(), TEXT, color);
    if let Some(span) = spec.spans.first_mut() {
        span.weight = Weight::Medium;
    }
    spec
}

fn place(tree: &mut Tree, label: &mut Label, x: f32, y: f32) {
    let width = label.implicit_width().ceil();
    let height = label.implicit_height().ceil();
    label.place(tree, x.round(), y.round(), width, height);
}

fn place_in(tree: &mut Tree, label: &mut Label, x: f32, top: f32, height: f32, max: f32) {
    let width = label.implicit_width().ceil().min(max.max(0.0));
    let label_height = label.implicit_height().ceil();
    label.place(
        tree,
        x.round(),
        (top + center(height, label_height)).round(),
        width,
        label_height,
    );
}

fn rect(tree: &mut Tree, parent: NodeId, color: Color) -> NodeId {
    tree.add(
        parent,
        Node::rect(0.0, 0.0, 0.0, 0.0, RectPaint::solid(color, 0.0)),
    )
}

fn area(input: &mut Input, node: NodeId) -> AreaId {
    let mut mouse = MouseArea::new(node);
    mouse.buttons = Buttons::LEFT_RIGHT;
    input.add(mouse)
}

#[derive(Clone, Copy, PartialEq)]
enum Tap {
    Toggle(&'static str),
    Run(&'static str),
    Suspend,
    Previous,
    PlayPause,
    Next,
}

struct Button {
    root: NodeId,
    area: AreaId,
    icon: Label,
    dot: NodeId,
    tap: Tap,
    hint: &'static str,
    ink: Color,
    filled: bool,
    shown: bool,
}

impl Button {
    #[allow(clippy::too_many_arguments)]
    fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        glyph: &str,
        ink: Color,
        tap: Tap,
        hint: &'static str,
    ) -> Self {
        let root = rect(tree, parent, Color::TRANSPARENT);
        let area = area(input, root);
        let icon = Label::new(tree, engine, root, spec(glyph, theme::icons(), ICON, ink));
        let dot = rect(tree, root, theme::green());
        tree.set_visible(dot, false);
        Self {
            root,
            area,
            icon,
            dot,
            tap,
            hint,
            ink,
            filled: false,
            shown: true,
        }
    }

    fn set_glyph(&mut self, engine: &mut TextEngine, glyph: &str, ink: Color) {
        self.ink = ink;
        self.icon
            .set_spec(engine, spec(glyph, theme::icons(), ICON, ink));
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32, size: f32) {
        tree.set_visible(self.root, self.shown);
        tree.set_pos(self.root, x.round(), y.round());
        tree.set_size(self.root, size, size);
        let width = self.icon.implicit_width().ceil();
        let height = self.icon.implicit_height().ceil();
        self.icon.place(
            tree,
            center(size, width).round(),
            center(size, height).round(),
            width,
            height,
        );
        tree.set_pos(self.dot, size - 9.0, 7.0);
        tree.set_size(self.dot, DOT, DOT);
    }

    fn paint(&mut self, tree: &mut Tree, input: &Input) {
        let hovered = input.contains_mouse(self.area);
        let fill = match (self.filled, hovered) {
            (true, true) => theme::lift(theme::text(), 0.08),
            (true, false) => theme::text(),
            (false, true) => theme::elevated(),
            (false, false) => Color::TRANSPARENT,
        };
        tree.set_fill(self.root, fill);
        self.icon
            .set_color(if self.filled { theme::bg() } else { self.ink });
        self.icon.sync(tree);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Switch {
    Wifi,
    Bluetooth,
    Vpn,
    Awake,
    Dnd,
    Mic,
}

struct Tile {
    kind: Switch,
    root: NodeId,
    area: AreaId,
    icon: Label,
    title: Label,
    detail: Label,
    on: bool,
    shown: bool,
}

impl Tile {
    fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        kind: Switch,
    ) -> Self {
        let root = rect(tree, parent, Color::TRANSPARENT);
        let area = area(input, root);
        let (glyph, name) = match kind {
            Switch::Wifi => ("󰤨", "wi-fi"),
            Switch::Bluetooth => ("󰂯", "bluetooth"),
            Switch::Vpn => ("󰦝", "vpn"),
            Switch::Awake => ("󰅶", "keep awake"),
            Switch::Dnd => ("󰂛", "do not disturb"),
            Switch::Mic => ("󰍬", "microphone"),
        };
        let icon = Label::new(
            tree,
            engine,
            root,
            spec(glyph, theme::icons(), ICON, theme::text()),
        );
        let title = Label::new(tree, engine, root, strong(name, theme::text()));
        let detail = Label::new(
            tree,
            engine,
            root,
            spec("", theme::font(), SMALL, theme::muted()),
        );
        Self {
            kind,
            root,
            area,
            icon,
            title,
            detail,
            on: false,
            shown: true,
        }
    }

    fn sync(&mut self, engine: &mut TextEngine, data: &PanelData) {
        let mic = data.audio.source().filter(|source| source.has_audio);
        let (on, shown, detail) = match self.kind {
            Switch::Wifi => (
                data.network_connected,
                data.available.wifi || data.network_connected,
                if data.network_connected {
                    data.network_name.clone()
                } else {
                    "off".to_string()
                },
            ),
            Switch::Bluetooth => (
                data.bluetooth_powered,
                data.available.bluetooth,
                if data.bluetooth_powered {
                    data.bluetooth_name.clone()
                } else {
                    "off".to_string()
                },
            ),
            Switch::Vpn => (
                data.vpn.state == VpnState::On,
                data.available.vpn,
                match data.vpn.state {
                    VpnState::On => data.vpn.target.clone(),
                    VpnState::Connecting => "connecting".to_string(),
                    VpnState::Disconnecting => "disconnecting".to_string(),
                    VpnState::Off => "off".to_string(),
                },
            ),
            Switch::Awake => (data.keep_awake, true, String::new()),
            Switch::Dnd => (data.dnd, true, String::new()),
            Switch::Mic => (
                mic.is_some_and(|source| !source.muted),
                mic.is_some(),
                String::new(),
            ),
        };
        self.on = on;
        self.shown = shown;
        self.detail
            .set_spec(engine, spec(&detail, theme::font(), SMALL, theme::muted()));
        if self.kind == Switch::Mic {
            let glyph = if on { "󰍬" } else { "󰍭" };
            self.icon
                .set_spec(engine, spec(glyph, theme::icons(), ICON, theme::text()));
        }
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32, width: f32) {
        tree.set_visible(self.root, self.shown);
        tree.set_pos(self.root, x.round(), y.round());
        tree.set_size(self.root, width, TILE);
        place(tree, &mut self.icon, TILE_PAD, TILE_PAD - 1.0);
        let detail_shown = !self.detail.text().is_empty();
        tree.set_visible(self.detail.node, detail_shown);
        let inner = width - TILE_PAD * 2.0;
        let detail_h = if detail_shown {
            self.detail.implicit_height().ceil()
        } else {
            0.0
        };
        let title_h = self.title.implicit_height().ceil();
        let bottom = TILE - TILE_PAD + 1.0;
        let title_y = bottom - detail_h - title_h;
        let title_w = self.title.implicit_width().ceil().min(inner);
        self.title
            .place(tree, TILE_PAD, title_y.round(), title_w, title_h);
        if detail_shown {
            let detail_w = self.detail.implicit_width().ceil().min(inner);
            self.detail.place(
                tree,
                TILE_PAD,
                (bottom - detail_h).round(),
                detail_w,
                detail_h,
            );
        }
    }

    fn paint(&mut self, tree: &mut Tree, input: &Input) {
        let hovered = input.contains_mouse(self.area);
        let (fill, border, ink, detail) = if self.on {
            (
                if hovered {
                    theme::lift(theme::text(), 0.08)
                } else {
                    theme::text()
                },
                Color::TRANSPARENT,
                theme::bg(),
                theme::bg().with_alpha(0.7),
            )
        } else {
            (
                if hovered {
                    theme::elevated()
                } else {
                    Color::TRANSPARENT
                },
                theme::line(),
                theme::text(),
                theme::muted(),
            )
        };
        tree.set_fill(self.root, fill);
        tree.set_border(self.root, border, if self.on { 0.0 } else { 1.0 });
        self.icon
            .set_color(if self.on { ink } else { theme::muted() });
        self.title.set_color(ink);
        self.detail.set_color(detail);
        for label in [&self.icon, &self.title, &self.detail] {
            label.sync(tree);
        }
    }

    fn action(&self, right: bool, data: &PanelData) -> Option<PanelAction> {
        Some(match (self.kind, right) {
            (Switch::Wifi, false) => PanelAction::Toggle("wifi"),
            (Switch::Wifi, true) => return None,
            (Switch::Bluetooth, false) => PanelAction::Toggle("bluetooth"),
            (Switch::Bluetooth, true) => PanelAction::BluetoothPower,
            (Switch::Vpn, false) => PanelAction::Toggle("vpn"),
            (Switch::Vpn, true) => PanelAction::Vpn(if data.vpn.state == VpnState::Off {
                VpnAction::Fastest
            } else {
                VpnAction::Disconnect
            }),
            (Switch::Awake, false) => PanelAction::ToggleKeepAwake,
            (Switch::Dnd, false) => PanelAction::ToggleDnd,
            (Switch::Mic, false) => PanelAction::ToggleMic,
            (_, true) => return None,
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Volume,
    Brightness,
}

struct Level {
    kind: Kind,
    name: Label,
    name_area: AreaId,
    value: Label,
    root: NodeId,
    area: AreaId,
    hit: NodeId,
    track: NodeId,
    fill: NodeId,
    knob: NodeId,
    level: f64,
    dragging: bool,
    shown: bool,
    track_x: f32,
    track_w: f32,
    hint: &'static str,
}

impl Level {
    fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        kind: Kind,
    ) -> Self {
        let root = tree.add(parent, Node::new(0.0, 0.0, 0.0, LEVEL));
        let track = rect(tree, root, theme::line());
        let fill = rect(tree, root, theme::text());
        let knob = rect(tree, root, theme::text());
        let (name, hint) = match kind {
            Kind::Volume => ("volume", "XF86AudioRaiseVolume / XF86AudioLowerVolume"),
            Kind::Brightness => ("brightness", "XF86MonBrightnessUp / XF86MonBrightnessDown"),
        };
        let name = Label::new(
            tree,
            engine,
            root,
            spec(name, theme::font(), TEXT, theme::muted()),
        );
        let name_area = {
            let mut mouse = MouseArea::new(name.node);
            mouse.buttons = Buttons::LEFT_RIGHT;
            input.add(mouse)
        };
        let value = Label::new(
            tree,
            engine,
            root,
            spec("", theme::icons(), TEXT - 0.7, theme::text()),
        );
        let hit = tree.add(root, Node::new(0.0, 0.0, 0.0, 0.0));
        let mut mouse = MouseArea::new(hit);
        mouse.cursor = platform::CursorShape::Default;
        let area = input.add(mouse);
        Self {
            kind,
            name,
            name_area,
            value,
            root,
            area,
            hit,
            track,
            fill,
            knob,
            level: 0.0,
            dragging: false,
            shown: true,
            track_x: 0.0,
            track_w: 0.0,
            hint,
        }
    }

    fn sync(&mut self, engine: &mut TextEngine, data: &PanelData) {
        let (level, text, shown) = match self.kind {
            Kind::Volume => (
                data.volume as f64,
                if data.muted {
                    "mute".to_string()
                } else {
                    format!("{}%", data.volume)
                },
                true,
            ),
            Kind::Brightness => (
                data.brightness as f64,
                format!("{}%", data.brightness),
                data.available.brightness,
            ),
        };
        if !self.dragging {
            self.level = level.clamp(0.0, 100.0);
        }
        self.shown = shown;
        let muted = self.kind == Kind::Volume && data.muted;
        self.value.set_spec(
            engine,
            spec(
                &text,
                theme::icons(),
                TEXT - 0.7,
                if muted { theme::muted() } else { theme::text() },
            ),
        );
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32, width: f32) {
        tree.set_visible(self.root, self.shown);
        tree.set_pos(self.root, x, y.round());
        tree.set_size(self.root, width, LEVEL);
        place(tree, &mut self.name, 0.0, 0.0);
        let value_w = self.value.implicit_width().ceil();
        place(tree, &mut self.value, width - value_w, 0.0);
        self.track_x = KNOB / 2.0;
        self.track_w = (width - KNOB).max(1.0);
        tree.set_pos(self.track, 0.0, LEVEL - KNOB / 2.0 - 1.0);
        tree.set_size(self.track, width, 2.0);
        tree.set_pos(self.hit, 0.0, LEVEL - KNOB - 3.0);
        tree.set_size(self.hit, width, KNOB + 6.0);
        self.layout_level(tree);
    }

    fn layout_level(&self, tree: &mut Tree) {
        let at = self.track_x + self.track_w * (self.level / 100.0) as f32;
        tree.set_pos(self.fill, 0.0, LEVEL - KNOB / 2.0 - 1.0);
        tree.set_size(self.fill, at, 2.0);
        tree.set_pos(self.knob, (at - KNOB / 2.0).round(), LEVEL - KNOB);
        tree.set_size(self.knob, KNOB, KNOB);
    }

    fn value_at(&self, tree: &Tree, x: f32, y: f32) -> Option<f64> {
        let inverse = tree.device_transform(self.root).invert()?;
        let mut point = ui::tiny_skia::Point::from_xy(x, y);
        inverse.map_point(&mut point);
        Some((((point.x - self.track_x) / self.track_w).clamp(0.0, 1.0) * 100.0) as f64)
    }

    fn drag(&mut self, tree: &mut Tree, x: f32, y: f32) -> Option<f64> {
        let value = self.value_at(tree, x, y)?.round();
        self.level = value;
        self.layout_level(tree);
        Some(value)
    }

    fn action(&self, value: f64) -> PanelAction {
        match self.kind {
            Kind::Volume => PanelAction::SetVolume(value),
            Kind::Brightness => PanelAction::SetBrightness(value),
        }
    }

    fn paint(&mut self, tree: &mut Tree, input: &Input, muted: bool) {
        let accent = if muted { theme::muted() } else { theme::text() };
        tree.set_fill(self.fill, accent);
        tree.set_fill(self.knob, accent);
        tree.set_fill(self.track, theme::line());
        let hovered = self.kind == Kind::Volume && input.contains_mouse(self.name_area);
        self.name.set_color(if hovered {
            theme::text()
        } else {
            theme::muted()
        });
        self.name.sync(tree);
        self.value.sync(tree);
    }
}

struct Media {
    root: NodeId,
    art_box: NodeId,
    glyph: Label,
    art: NodeId,
    title: Label,
    artist: Label,
    buttons: [Button; 3],
    shown: bool,
}

impl Media {
    fn new(tree: &mut Tree, input: &mut Input, engine: &mut TextEngine, parent: NodeId) -> Self {
        let root = rect(tree, parent, Color::TRANSPARENT);
        let art_box = rect(tree, root, theme::surface());
        let glyph = Label::new(
            tree,
            engine,
            art_box,
            spec("󰝚", theme::icons(), ICON + 2.0, theme::muted()),
        );
        let art = tree.add(art_box, Node::new(0.0, 0.0, ART, ART));
        let title = Label::new(
            tree,
            engine,
            root,
            spec("", theme::font(), TEXT, theme::text()),
        );
        let artist = Label::new(
            tree,
            engine,
            root,
            spec("", theme::font(), TEXT, theme::muted()),
        );
        let buttons = [
            Button::new(
                tree,
                input,
                engine,
                root,
                "󰒮",
                theme::muted(),
                Tap::Previous,
                "",
            ),
            Button::new(
                tree,
                input,
                engine,
                root,
                "󰏤",
                theme::text(),
                Tap::PlayPause,
                "",
            ),
            Button::new(
                tree,
                input,
                engine,
                root,
                "󰒭",
                theme::muted(),
                Tap::Next,
                "",
            ),
        ];
        Self {
            root,
            art_box,
            glyph,
            art,
            title,
            artist,
            buttons,
            shown: false,
        }
    }

    fn sync(&mut self, tree: &mut Tree, engine: &mut TextEngine, data: &PanelData) {
        self.shown = data.media.is_some();
        let Some(track) = &data.media else {
            return;
        };
        let mut title = spec(&track.title, theme::font(), TEXT, theme::text());
        if let Some(span) = title.spans.first_mut() {
            span.weight = Weight::Medium;
        }
        self.title.set_spec(engine, title);
        let artist = if track.artist.is_empty() {
            track.app().to_string()
        } else {
            track.artist.clone()
        };
        self.artist
            .set_spec(engine, spec(&artist, theme::font(), TEXT, theme::muted()));
        let [previous, toggle, next] = &mut self.buttons;
        previous.shown = track.can_previous;
        next.shown = track.can_next;
        toggle.filled = true;
        toggle.set_glyph(engine, if track.playing { "󰏤" } else { "󰐊" }, theme::text());
        if let Some(node) = tree.get_mut(self.art) {
            node.paint = data.media_art.0.clone().map_or(Paint::None, Paint::Image);
        }
        tree.set_visible(self.glyph.node, data.media_art.0.is_none());
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32, width: f32) {
        tree.set_visible(self.root, self.shown);
        tree.set_pos(self.root, x, y.round());
        tree.set_size(self.root, width, MEDIA);
        tree.set_border(self.root, theme::line(), 1.0);
        let inset = (MEDIA - ART) / 2.0;
        tree.set_pos(self.art_box, inset, inset);
        tree.set_size(self.art_box, ART, ART);
        tree.set_size(self.art, ART, ART);
        let gw = self.glyph.implicit_width().ceil();
        let gh = self.glyph.implicit_height().ceil();
        self.glyph.place(
            tree,
            center(ART, gw).round(),
            center(ART, gh).round(),
            gw,
            gh,
        );
        let mut right = width - inset;
        for button in self.buttons.iter_mut().rev() {
            if !button.shown {
                tree.set_visible(button.root, false);
                continue;
            }
            right -= BUTTON - 4.0;
            button.place(tree, right, center(MEDIA, BUTTON - 4.0), BUTTON - 4.0);
            right -= 4.0;
        }
        let text_x = inset + ART + 10.0;
        let max = (right - text_x - 8.0).max(0.0);
        let th = self.title.implicit_height().ceil();
        let ah = self.artist.implicit_height().ceil();
        let top = center(MEDIA, th + ah + 2.0);
        place_in(tree, &mut self.title, text_x, top, th, max);
        place_in(tree, &mut self.artist, text_x, top + th + 2.0, ah, max);
    }

    fn paint(&mut self, tree: &mut Tree, input: &Input) {
        for button in &mut self.buttons {
            button.paint(tree, input);
        }
        self.title.sync(tree);
        self.artist.sync(tree);
        self.glyph.sync(tree);
    }
}

struct Stat {
    caption: Label,
    value: Label,
}

pub struct PlainControl {
    pub root: NodeId,
    title: Label,
    clock: Label,
    header_rule: NodeId,
    footer_rule: NodeId,
    tiles: Vec<Tile>,
    volume: Level,
    brightness: Level,
    media: Media,
    stats: Vec<Stat>,
    stat_rules: Vec<NodeId>,
    footer: Vec<Button>,
    data: PanelData,
    width: f32,
    height: f32,
}

impl PlainControl {
    pub fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        data: &PanelData,
    ) -> Self {
        let root = tree.add(parent, Node::new(0.0, 0.0, 0.0, 0.0));
        let title = Label::new(tree, engine, root, strong("control", theme::text()));
        let clock = Label::new(
            tree,
            engine,
            root,
            spec("", theme::font(), TEXT, theme::muted()),
        );
        let header_rule = rect(tree, root, theme::line());
        let footer_rule = rect(tree, root, theme::line());
        let tiles = [
            Switch::Wifi,
            Switch::Bluetooth,
            Switch::Vpn,
            Switch::Awake,
            Switch::Dnd,
            Switch::Mic,
        ]
        .into_iter()
        .map(|kind| Tile::new(tree, input, engine, root, kind))
        .collect();
        let volume = Level::new(tree, input, engine, root, Kind::Volume);
        let brightness = Level::new(tree, input, engine, root, Kind::Brightness);
        let media = Media::new(tree, input, engine, root);
        let stats = ["cpu", "memory", "battery"]
            .into_iter()
            .map(|caption| Stat {
                caption: Label::new(
                    tree,
                    engine,
                    root,
                    spec(caption, theme::font(), SMALL, theme::muted()),
                ),
                value: Label::new(
                    tree,
                    engine,
                    root,
                    spec("", theme::icons(), TEXT - 0.7, theme::text()),
                ),
            })
            .collect();
        let stat_rules = (0..4).map(|_| rect(tree, root, theme::line())).collect();
        let footer = [
            (
                "󰂚",
                theme::text(),
                Tap::Toggle("notifications"),
                "Super + N",
            ),
            ("󰅍", theme::text(), Tap::Toggle("clipboard"), "Super + C"),
            ("󰄀", theme::text(), Tap::Run("screenshot"), "Print"),
            ("󰸉", theme::text(), Tap::Toggle("wallpapers"), "Super + B"),
            ("󰌾", theme::text(), Tap::Run("lock"), "Super + Ctrl + L"),
            ("󰒲", theme::text(), Tap::Suspend, ""),
            ("󰐥", theme::red(), Tap::Toggle("power"), ""),
        ]
        .into_iter()
        .map(|(glyph, ink, tap, hint)| {
            Button::new(tree, input, engine, root, glyph, ink, tap, hint)
        })
        .collect();
        let mut panel = Self {
            root,
            title,
            clock,
            header_rule,
            footer_rule,
            tiles,
            volume,
            brightness,
            media,
            stats,
            stat_rules,
            footer,
            data: PanelData::default(),
            width: 0.0,
            height: 0.0,
        };
        panel.sync(tree, engine, data, 0.0);
        panel
    }

    pub fn areas(&self) -> Vec<AreaId> {
        let mut areas: Vec<AreaId> = self.tiles.iter().map(|tile| tile.area).collect();
        areas.extend([
            self.volume.area,
            self.volume.name_area,
            self.brightness.area,
            self.brightness.name_area,
        ]);
        areas.extend(self.media.buttons.iter().map(|button| button.area));
        areas.extend(self.footer.iter().map(|button| button.area));
        areas
    }

    pub fn sync(
        &mut self,
        tree: &mut Tree,
        engine: &mut TextEngine,
        data: &PanelData,
        _now: Millis,
    ) {
        self.data = data.clone();
        let mut clock = spec(&data.time, theme::icons(), TEXT - 0.7, theme::text());
        let mut date = Span::new(format!("  ·  {}", data.date), theme::font(), TEXT);
        date.color = Some(theme::muted());
        clock.spans.push(date);
        self.clock.set_spec(engine, clock);
        for tile in &mut self.tiles {
            tile.sync(engine, data);
        }
        self.volume.sync(engine, data);
        self.brightness.sync(engine, data);
        self.media.sync(tree, engine, data);
        let cpu = data
            .resources
            .cpu
            .map_or_else(|| "…".to_string(), |cpu| format!("{cpu}%"));
        let memory = format!(
            "{:.1} / {:.1}G",
            data.resources.ram_used, data.resources.ram_total
        );
        let battery = data
            .power
            .battery
            .as_ref()
            .filter(|battery| battery.present)
            .map(|battery| {
                format!(
                    "{}%{}",
                    battery.percentage.round().clamp(0.0, 100.0),
                    if data.battery_plugged { " ac" } else { "" }
                )
            })
            .unwrap_or_else(|| "none".to_string());
        for (stat, value) in self.stats.iter_mut().zip([cpu, memory, battery]) {
            stat.value.set_spec(
                engine,
                spec(&value, theme::icons(), TEXT - 0.7, theme::text()),
            );
        }
        for button in &mut self.footer {
            button.shown = match button.tap {
                Tap::Toggle("clipboard") => data.available.clipboard,
                Tap::Run("screenshot") => data.available.screenshot,
                _ => true,
            };
            if button.tap == Tap::Toggle("notifications") {
                tree.set_visible(button.dot, !data.notifications.is_empty() && !data.dnd);
                tree.set_fill(button.dot, theme::green());
            }
        }
        if self.width > 0.0 {
            let (width, height) = (self.width, self.height);
            self.layout(tree, width, height);
        }
    }

    pub fn layout(&mut self, tree: &mut Tree, width: f32, height: f32) {
        self.width = width;
        self.height = height;
        tree.set_size(self.root, width, height);
        let title_h = self.title.implicit_height().ceil();
        place(tree, &mut self.title, PAD, center(HEADER, title_h));
        let clock_w = self.clock.implicit_width().ceil();
        let clock_h = self.clock.implicit_height().ceil();
        place(
            tree,
            &mut self.clock,
            width - PAD - clock_w,
            center(HEADER, clock_h),
        );
        tree.set_pos(self.header_rule, 0.0, HEADER - 1.0);
        tree.set_size(self.header_rule, width, 1.0);
        let inner = width - PAD * 2.0;
        let mut y = HEADER + PAD;
        let shown: Vec<usize> = (0..self.tiles.len())
            .filter(|index| self.tiles[*index].shown)
            .collect();
        let full_rows = shown.len() / 3 * 3;
        for (slot, index) in shown.iter().enumerate() {
            let columns = if slot < full_rows {
                3
            } else {
                shown.len() - full_rows
            };
            let tile_w = (inner - GAP * (columns as f32 - 1.0)) / columns as f32;
            let column = (slot % 3) as f32;
            let row = (slot / 3) as f32;
            self.tiles[*index].place(
                tree,
                PAD + column * (tile_w + GAP),
                y + row * (TILE + GAP),
                tile_w,
            );
        }
        for tile in &mut self.tiles {
            if !tile.shown {
                tree.set_visible(tile.root, false);
            }
        }
        let rows = shown.len().div_ceil(3) as f32;
        y += rows * TILE + (rows - 1.0).max(0.0) * GAP + SECTION + 3.0;
        self.volume.place(tree, PAD, y, inner);
        y += LEVEL + SECTION - 2.0;
        if self.brightness.shown {
            self.brightness.place(tree, PAD, y, inner);
            y += LEVEL + SECTION - 2.0;
        } else {
            tree.set_visible(self.brightness.root, false);
        }
        y += 3.0;
        if self.media.shown {
            self.media.place(tree, PAD, y, inner);
            y += MEDIA + SECTION;
        } else {
            tree.set_visible(self.media.root, false);
        }
        let cell = inner / 3.0;
        for (index, stat) in self.stats.iter_mut().enumerate() {
            let x = PAD + index as f32 * cell + if index == 0 { 0.0 } else { 10.0 };
            let ch = stat.caption.implicit_height().ceil();
            let vh = stat.value.implicit_height().ceil();
            let top = y + center(STATS, ch + vh + 2.0);
            place_in(tree, &mut stat.caption, x, top, ch, cell - 12.0);
            place_in(tree, &mut stat.value, x, top + ch + 2.0, vh, cell - 12.0);
        }
        let rules = [
            (PAD, y, inner, 1.0),
            (PAD, y + STATS - 1.0, inner, 1.0),
            (PAD + cell, y, 1.0, STATS),
            (PAD + cell * 2.0, y, 1.0, STATS),
        ];
        for (node, (x, ry, w, h)) in self.stat_rules.iter().zip(rules) {
            tree.set_pos(*node, x.round(), ry.round());
            tree.set_size(*node, w, h);
        }
        let footer_y = height - FOOTER;
        tree.set_pos(self.footer_rule, 0.0, footer_y);
        tree.set_size(self.footer_rule, width, 1.0);
        let button_y = footer_y + center(FOOTER, BUTTON);
        let (left, right): (Vec<&mut Button>, Vec<&mut Button>) =
            self.footer.iter_mut().partition(|button| {
                matches!(
                    button.tap,
                    Tap::Toggle("notifications" | "clipboard" | "wallpapers")
                        | Tap::Run("screenshot")
                )
            });
        let mut x = PAD - 6.0;
        for button in left {
            if button.shown {
                button.place(tree, x, button_y, BUTTON);
                x += BUTTON + 2.0;
            } else {
                tree.set_visible(button.root, false);
            }
        }
        let mut x = width - PAD + 6.0;
        for button in right.into_iter().rev() {
            x -= BUTTON;
            button.place(tree, x, button_y, BUTTON);
            x -= 2.0;
        }
    }

    pub fn tick(&mut self, tree: &mut Tree, input: &Input, _now: Millis) -> bool {
        for tile in &mut self.tiles {
            tile.paint(tree, input);
        }
        let muted = self.data.muted;
        self.volume.paint(tree, input, muted);
        self.brightness.paint(tree, input, false);
        self.media.paint(tree, input);
        for button in &mut self.footer {
            button.paint(tree, input);
        }
        for label in [&self.title, &self.clock] {
            label.sync(tree);
        }
        for stat in &self.stats {
            stat.caption.sync(tree);
            stat.value.sync(tree);
        }
        false
    }

    pub fn settle(&mut self, tree: &mut Tree, input: &Input) {
        self.tick(tree, input, 0.0);
    }

    pub fn handle(
        &mut self,
        tree: &mut Tree,
        events: &[InputEvent],
        pointer: (f32, f32),
    ) -> Vec<PanelAction> {
        let mut actions = Vec::new();
        for event in events {
            match *event {
                InputEvent::Press(area, MouseButton::Left) => {
                    for level in [&mut self.volume, &mut self.brightness] {
                        if area == level.area {
                            level.dragging = true;
                            if let Some(value) = level.drag(tree, pointer.0, pointer.1) {
                                actions.push(level.action(value));
                            }
                        }
                    }
                }
                InputEvent::Release(area, MouseButton::Left) => {
                    for level in [&mut self.volume, &mut self.brightness] {
                        if area == level.area && level.dragging {
                            level.dragging = false;
                            if let Some(value) = level.drag(tree, pointer.0, pointer.1) {
                                actions.push(level.action(value));
                            }
                        }
                    }
                }
                InputEvent::Click(area, button) => {
                    if let Some(action) = self.click(area, button) {
                        actions.push(action);
                    }
                }
                _ => {}
            }
        }
        actions
    }

    pub fn motion(&mut self, tree: &mut Tree, input: &Input, x: f32, y: f32) -> Vec<PanelAction> {
        let mut actions = Vec::new();
        for level in [&mut self.volume, &mut self.brightness] {
            if level.dragging
                && input.pressed(level.area)
                && let Some(value) = level.drag(tree, x, y)
            {
                actions.push(level.action(value));
            }
        }
        actions
    }

    fn click(&self, area: AreaId, button: MouseButton) -> Option<PanelAction> {
        let right = button == MouseButton::Right;
        if let Some(tile) = self.tiles.iter().find(|tile| tile.area == area) {
            return tile.action(right, &self.data);
        }
        if area == self.volume.name_area {
            return Some(if right {
                PanelAction::Toggle("audio")
            } else {
                PanelAction::ToggleMute
            });
        }
        let button = self
            .footer
            .iter()
            .chain(self.media.buttons.iter())
            .find(|button| button.area == area)?;
        if right {
            return None;
        }
        Some(match button.tap {
            Tap::Toggle(name) => PanelAction::Toggle(name),
            Tap::Run(name) => PanelAction::Run(name),
            Tap::Suspend => PanelAction::Suspend,
            Tap::Previous => PanelAction::Media(services::media::Command::Previous),
            Tap::PlayPause => PanelAction::Media(services::media::Command::Toggle),
            Tap::Next => PanelAction::Media(services::media::Command::Next),
        })
    }

    pub fn tooltip(&self, input: &Input) -> Option<TooltipSpot> {
        for button in &self.footer {
            if button.shown && !button.hint.is_empty() && input.contains_mouse(button.area) {
                return Some(TooltipSpot {
                    key: button.area,
                    text: button.hint.to_string(),
                    node: button.root,
                    width: BUTTON,
                    height: BUTTON,
                });
            }
        }
        for level in [&self.volume, &self.brightness] {
            if level.shown && input.contains_mouse(level.area) {
                return Some(TooltipSpot {
                    key: level.area,
                    text: level.hint.to_string(),
                    node: level.root,
                    width: self.width - PAD * 2.0,
                    height: LEVEL,
                });
            }
        }
        None
    }
}
