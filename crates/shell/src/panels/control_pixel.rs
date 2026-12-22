use platform::MouseButton;
use ui::{
    Color, Node, NodeId, Paint, RectPaint, TextEngine, TextSpec, Tree,
    anim::Millis,
    input::{AreaId, Buttons, Input, InputEvent, MouseArea},
    layout::center,
    widgets::Label,
};

use super::{PanelAction, PanelData, TooltipSpot, VpnAction};
use crate::{theme, vpnctl::VpnState};

pub const WIDTH: f64 = 520.0;
pub const HEIGHT: f64 = 520.0;

const PAD: f32 = 20.0;
const SMALL: f32 = 9.0;
const BIG: f32 = 18.0;
const ROW: f32 = 21.0;
const ROW_GAP: f32 = 2.0;
const BOX: f32 = 9.0;
const SEGMENTS: usize = 28;
const MINI: usize = 12;
const METER: f32 = 30.0;
const MEDIA: f32 = 40.0;
const BUTTON: f32 = 20.0;
const SECTION: f32 = 14.0;

fn spec(text: &str, size: f32, color: Color) -> TextSpec {
    TextSpec::plain(text, theme::font(), size, color)
}

fn label(
    tree: &mut Tree,
    engine: &mut TextEngine,
    parent: NodeId,
    text: &str,
    size: f32,
    color: Color,
) -> Label {
    Label::new(tree, engine, parent, spec(text, size, color))
}

fn place(tree: &mut Tree, label: &mut Label, x: f32, y: f32) {
    let width = label.implicit_width().ceil();
    let height = label.implicit_height().ceil();
    label.place(tree, x.round(), y.round(), width, height);
}

fn place_max(tree: &mut Tree, label: &mut Label, x: f32, y: f32, max: f32) {
    let width = label.implicit_width().ceil().min(max.max(0.0));
    let height = label.implicit_height().ceil();
    label.place(tree, x.round(), y.round(), width, height);
}

fn rect(tree: &mut Tree, parent: NodeId, color: Color, radius: f32) -> NodeId {
    tree.add(
        parent,
        Node::rect(0.0, 0.0, 0.0, 0.0, RectPaint::solid(color, radius)),
    )
}

fn put(tree: &mut Tree, node: NodeId, x: f32, y: f32, w: f32, h: f32) {
    tree.set_pos(node, x.round(), y.round());
    tree.set_size(node, w.round().max(0.0), h.round().max(0.0));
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
    text: Label,
    tap: Tap,
    hint: &'static str,
    ink: Color,
    hot: bool,
    shown: bool,
}

impl Button {
    #[allow(clippy::too_many_arguments)]
    fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        text: &str,
        ink: Color,
        tap: Tap,
        hint: &'static str,
    ) -> Self {
        let root = rect(tree, parent, Color::TRANSPARENT, 4.0);
        let area = area(input, root);
        let text = label(tree, engine, root, text, SMALL, ink);
        Self {
            root,
            area,
            text,
            tap,
            hint,
            ink,
            hot: false,
            shown: true,
        }
    }

    fn width(&self) -> f32 {
        self.text.implicit_width().ceil() + 10.0
    }

    fn set_text(&mut self, engine: &mut TextEngine, text: &str) {
        self.text.set_spec(engine, spec(text, SMALL, self.ink));
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32) {
        tree.set_visible(self.root, self.shown);
        let w = self.width();
        put(tree, self.root, x, y, w, BUTTON);
        let tw = self.text.implicit_width().ceil();
        let th = self.text.implicit_height().ceil();
        self.text
            .place(tree, 5.0, center(BUTTON, th).round(), tw, th);
    }

    fn paint(&mut self, tree: &mut Tree, input: &Input) {
        let hovered = input.contains_mouse(self.area);
        let (fill, ink) = match (self.hot, hovered) {
            (true, _) => (crate::cyber::hot(), theme::bg()),
            (false, true) => (theme::text(), theme::bg()),
            (false, false) => (Color::TRANSPARENT, self.ink),
        };
        tree.set_fill(self.root, fill);
        self.text.set_color(ink);
        self.text.sync(tree);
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

struct Row {
    kind: Switch,
    root: NodeId,
    area: AreaId,
    mark: NodeId,
    name: Label,
    value: Label,
    on: bool,
    shown: bool,
}

impl Row {
    fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        kind: Switch,
    ) -> Self {
        let root = rect(tree, parent, Color::TRANSPARENT, 0.0);
        let area = area(input, root);
        let mark = rect(tree, root, crate::cyber::hot(), 0.0);
        let name = match kind {
            Switch::Wifi => "wi-fi",
            Switch::Bluetooth => "bluetooth",
            Switch::Vpn => "vpn tunnel",
            Switch::Awake => "keep awake",
            Switch::Dnd => "do not disturb",
            Switch::Mic => "microphone",
        };
        let name = label(tree, engine, root, name, SMALL, theme::text());
        let value = label(tree, engine, root, "", SMALL, theme::muted());
        Self {
            kind,
            root,
            area,
            mark,
            name,
            value,
            on: false,
            shown: true,
        }
    }

    fn sync(&mut self, engine: &mut TextEngine, data: &PanelData) {
        let mic = data.audio.source().filter(|source| source.has_audio);
        let state = |on: bool| if on { "online" } else { "offline" }.to_string();
        let (on, shown, value) = match self.kind {
            Switch::Wifi => (
                data.network_connected,
                data.available.wifi || data.network_connected,
                if data.network_connected {
                    data.network_name.clone()
                } else {
                    "offline".to_string()
                },
            ),
            Switch::Bluetooth => (
                data.bluetooth_powered,
                data.available.bluetooth,
                if data.bluetooth_powered && !data.bluetooth_name.is_empty() {
                    data.bluetooth_name.clone()
                } else {
                    state(data.bluetooth_powered)
                },
            ),
            Switch::Vpn => (
                data.vpn.state == VpnState::On,
                data.available.vpn,
                match data.vpn.state {
                    VpnState::On => data.vpn.target.clone(),
                    VpnState::Connecting => "handshake...".to_string(),
                    VpnState::Disconnecting => "dropping...".to_string(),
                    VpnState::Off => "exposed".to_string(),
                },
            ),
            Switch::Awake => (
                data.keep_awake,
                true,
                if data.keep_awake { "locked on" } else { "idle" }.to_string(),
            ),
            Switch::Dnd => (
                data.dnd,
                true,
                if data.dnd { "silenced" } else { "open" }.to_string(),
            ),
            Switch::Mic => (
                mic.is_some_and(|source| !source.muted),
                mic.is_some(),
                if mic.is_some_and(|source| !source.muted) {
                    "live"
                } else {
                    "muted"
                }
                .to_string(),
            ),
        };
        self.on = on;
        self.shown = shown;
        let color = if self.kind == Switch::Vpn && !on {
            theme::red()
        } else if on {
            theme::text()
        } else {
            theme::muted()
        };
        self.value.set_spec(engine, spec(&value, SMALL, color));
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32, width: f32) {
        tree.set_visible(self.root, self.shown);
        put(tree, self.root, x, y, width, ROW);
        put(tree, self.mark, 6.0, center(ROW, BOX), BOX, BOX);
        let nh = self.name.implicit_height().ceil();
        place(tree, &mut self.name, 6.0 + BOX + 8.0, center(ROW, nh));
        let vw = self.value.implicit_width().ceil().min(width * 0.5);
        let vh = self.value.implicit_height().ceil();
        place_max(
            tree,
            &mut self.value,
            width - 6.0 - vw,
            center(ROW, vh),
            width * 0.5,
        );
    }

    fn paint(&mut self, tree: &mut Tree, input: &Input) {
        let hovered = input.contains_mouse(self.area);
        tree.set_fill(
            self.root,
            if hovered {
                theme::surface()
            } else {
                Color::TRANSPARENT
            },
        );
        tree.set_fill(
            self.mark,
            if self.on {
                crate::cyber::hot()
            } else {
                Color::TRANSPARENT
            },
        );
        tree.set_border(
            self.mark,
            if self.on {
                crate::cyber::hot()
            } else {
                theme::line()
            },
            1.0,
        );
        self.name.set_color(if self.on {
            theme::text()
        } else {
            theme::muted()
        });
        self.name.sync(tree);
        self.value.sync(tree);
    }

    fn action(&self, right: bool, data: &PanelData) -> Option<PanelAction> {
        Some(match (self.kind, right) {
            (Switch::Wifi, false) => PanelAction::Toggle("wifi"),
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

struct Meter {
    kind: Kind,
    root: NodeId,
    area: AreaId,
    name_area: AreaId,
    name: Label,
    value: Label,
    cells: Vec<NodeId>,
    level: f64,
    muted: bool,
    dragging: bool,
    shown: bool,
    track_x: f32,
    track_w: f32,
    hint: &'static str,
}

impl Meter {
    fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        kind: Kind,
    ) -> Self {
        let root = tree.add(parent, Node::new(0.0, 0.0, 0.0, METER));
        let (name, hint) = match kind {
            Kind::Volume => ("vol", "XF86AudioRaiseVolume / XF86AudioLowerVolume"),
            Kind::Brightness => ("lum", "XF86MonBrightnessUp / XF86MonBrightnessDown"),
        };
        let name = label(tree, engine, root, name, SMALL, theme::muted());
        let name_area = {
            let mut mouse = MouseArea::new(name.node);
            mouse.buttons = Buttons::LEFT_RIGHT;
            input.add(mouse)
        };
        let value = label(tree, engine, root, "", BIG, theme::text());
        let cells = (0..SEGMENTS)
            .map(|_| rect(tree, root, theme::line(), 0.0))
            .collect();
        let mut mouse = MouseArea::new(root);
        mouse.cursor = platform::CursorShape::Default;
        let area = input.add(mouse);
        Self {
            kind,
            root,
            area,
            name_area,
            name,
            value,
            cells,
            level: 0.0,
            muted: false,
            dragging: false,
            shown: true,
            track_x: 0.0,
            track_w: 0.0,
            hint,
        }
    }

    fn sync(&mut self, engine: &mut TextEngine, data: &PanelData) {
        let (level, shown) = match self.kind {
            Kind::Volume => (data.volume as f64, true),
            Kind::Brightness => (data.brightness as f64, data.available.brightness),
        };
        if !self.dragging {
            self.level = level.clamp(0.0, 100.0);
        }
        self.shown = shown;
        self.muted = self.kind == Kind::Volume && data.muted;
        self.set_value(engine);
    }

    fn set_value(&mut self, engine: &mut TextEngine) {
        let text = if self.muted {
            "--".to_string()
        } else {
            format!("{:02}", (self.level.round() as u32).min(99))
        };
        self.value.set_spec(
            engine,
            spec(
                &text,
                BIG,
                if self.muted {
                    theme::muted()
                } else {
                    theme::text()
                },
            ),
        );
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32, width: f32) {
        tree.set_visible(self.root, self.shown);
        put(tree, self.root, x, y, width, METER);
        let nh = self.name.implicit_height().ceil();
        place(tree, &mut self.name, 0.0, center(METER, nh));
        let value_w = 30.0;
        let vh = self.value.implicit_height().ceil();
        let vw = self.value.implicit_width().ceil();
        place(tree, &mut self.value, width - vw, center(METER, vh));
        self.track_x = 34.0;
        self.track_w = (width - self.track_x - value_w - 10.0).max(1.0);
        self.layout_cells(tree);
    }

    fn layout_cells(&self, tree: &mut Tree) {
        let gap = 2.0;
        let cell = ((self.track_w - gap * (SEGMENTS as f32 - 1.0)) / SEGMENTS as f32)
            .floor()
            .max(1.0);
        let lit = ((self.level / 100.0) * SEGMENTS as f64).round() as usize;
        for (index, node) in self.cells.iter().enumerate() {
            let x = self.track_x + index as f32 * (cell + gap);
            let tall = if index % 7 == 6 { 14.0 } else { 10.0 };
            put(tree, *node, x, center(METER, tall), cell, tall);
            let color = if index < lit {
                if self.muted {
                    theme::muted()
                } else if index + 1 == lit {
                    theme::text()
                } else {
                    crate::cyber::hot()
                }
            } else {
                theme::line()
            };
            tree.set_fill(*node, color);
        }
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
        self.layout_cells(tree);
        Some(value)
    }

    fn action(&self, value: f64) -> PanelAction {
        match self.kind {
            Kind::Volume => PanelAction::SetVolume(value),
            Kind::Brightness => PanelAction::SetBrightness(value),
        }
    }

    fn paint(&mut self, tree: &mut Tree, input: &Input) {
        let hovered = self.kind == Kind::Volume && input.contains_mouse(self.name_area);
        self.name.set_color(if hovered {
            crate::cyber::hot()
        } else {
            theme::muted()
        });
        self.name.sync(tree);
        self.value.sync(tree);
    }
}

struct Mini {
    name: Label,
    value: Label,
    cells: Vec<NodeId>,
    level: f64,
}

impl Mini {
    fn new(tree: &mut Tree, engine: &mut TextEngine, parent: NodeId, name: &str) -> Self {
        Self {
            name: label(tree, engine, parent, name, SMALL, theme::muted()),
            value: label(tree, engine, parent, "", SMALL, theme::text()),
            cells: (0..MINI)
                .map(|_| rect(tree, parent, theme::line(), 0.0))
                .collect(),
            level: 0.0,
        }
    }

    fn set(&mut self, engine: &mut TextEngine, level: f64, text: &str) {
        self.level = level.clamp(0.0, 100.0);
        self.value
            .set_spec(engine, spec(text, SMALL, theme::text()));
    }

    fn place(&mut self, tree: &mut Tree, right: f32, y: f32) {
        let cell = 4.0;
        let gap = 1.0;
        let track = MINI as f32 * (cell + gap) - gap;
        let value_w = 34.0;
        let x = right - value_w - 8.0 - track;
        let nh = self.name.implicit_height().ceil();
        let nw = self.name.implicit_width().ceil();
        place(tree, &mut self.name, x - 8.0 - nw, y);
        let lit = ((self.level / 100.0) * MINI as f64).round() as usize;
        for (index, node) in self.cells.iter().enumerate() {
            put(
                tree,
                *node,
                x + index as f32 * (cell + gap),
                y + 1.0,
                cell,
                (nh - 2.0).max(4.0),
            );
            tree.set_fill(
                *node,
                if index < lit {
                    crate::cyber::hot()
                } else {
                    theme::line()
                },
            );
        }
        let vw = self.value.implicit_width().ceil();
        place(tree, &mut self.value, right - vw, y);
    }

    fn sync(&self, tree: &mut Tree) {
        self.name.sync(tree);
        self.value.sync(tree);
    }
}

struct Section {
    tick: NodeId,
    rule: NodeId,
    title: Label,
}

impl Section {
    fn new(tree: &mut Tree, engine: &mut TextEngine, parent: NodeId, title: &str) -> Self {
        Self {
            tick: rect(tree, parent, crate::cyber::hot(), 0.0),
            rule: rect(tree, parent, theme::line(), 0.0),
            title: label(
                tree,
                engine,
                parent,
                &format!("// {title}"),
                SMALL,
                theme::muted(),
            ),
        }
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32, width: f32, shown: bool) {
        for node in [self.tick, self.rule, self.title.node] {
            tree.set_visible(node, shown);
        }
        let th = self.title.implicit_height().ceil();
        let tw = self.title.implicit_width().ceil();
        place(tree, &mut self.title, x, y);
        let mid = y + (th / 2.0).round();
        put(
            tree,
            self.rule,
            x + tw + 8.0,
            mid,
            (width - tw - 8.0).max(0.0),
            1.0,
        );
        put(tree, self.tick, x + width - 14.0, mid - 1.0, 14.0, 3.0);
    }
}

struct Media {
    root: NodeId,
    art: NodeId,
    title: Label,
    artist: Label,
    buttons: [Button; 3],
    shown: bool,
}

impl Media {
    fn new(tree: &mut Tree, input: &mut Input, engine: &mut TextEngine, parent: NodeId) -> Self {
        let root = tree.add(parent, Node::new(0.0, 0.0, 0.0, MEDIA));
        let art = tree.add(root, Node::new(0.0, 0.0, MEDIA, MEDIA));
        let title = label(tree, engine, root, "", SMALL, theme::text());
        let artist = label(tree, engine, root, "", SMALL, theme::muted());
        let buttons = [
            Button::new(
                tree,
                input,
                engine,
                root,
                "[<<]",
                theme::muted(),
                Tap::Previous,
                "",
            ),
            Button::new(
                tree,
                input,
                engine,
                root,
                "[||]",
                theme::text(),
                Tap::PlayPause,
                "",
            ),
            Button::new(
                tree,
                input,
                engine,
                root,
                "[>>]",
                theme::muted(),
                Tap::Next,
                "",
            ),
        ];
        Self {
            root,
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
        self.title.set_spec(
            engine,
            spec(&format!("► {}", track.title), SMALL, theme::text()),
        );
        let artist = if track.artist.is_empty() {
            track.app().to_string()
        } else {
            track.artist.clone()
        };
        self.artist
            .set_spec(engine, spec(&artist, SMALL, theme::muted()));
        let [previous, toggle, next] = &mut self.buttons;
        previous.shown = track.can_previous;
        next.shown = track.can_next;
        toggle.set_text(engine, if track.playing { "[||]" } else { "[>>]" });
        toggle.hot = true;
        if let Some(node) = tree.get_mut(self.art) {
            node.paint = data.media_art.0.clone().map_or(Paint::None, Paint::Image);
        }
    }

    fn place(&mut self, tree: &mut Tree, x: f32, y: f32, width: f32) {
        tree.set_visible(self.root, self.shown);
        put(tree, self.root, x, y, width, MEDIA);
        put(tree, self.art, 0.0, 0.0, MEDIA, MEDIA);
        let mut right = width;
        for button in self.buttons.iter_mut().rev() {
            if !button.shown {
                tree.set_visible(button.root, false);
                continue;
            }
            right -= button.width();
            button.place(tree, right, center(MEDIA, BUTTON));
            right -= 2.0;
        }
        let text_x = MEDIA + 10.0;
        let max = (right - text_x - 8.0).max(0.0);
        let th = self.title.implicit_height().ceil();
        let ah = self.artist.implicit_height().ceil();
        let top = center(MEDIA, th + ah + 3.0);
        place_max(tree, &mut self.title, text_x, top, max);
        place_max(
            tree,
            &mut self.artist,
            text_x + 11.0,
            top + th + 3.0,
            max - 11.0,
        );
    }

    fn paint(&mut self, tree: &mut Tree, input: &Input) {
        for button in &mut self.buttons {
            button.paint(tree, input);
        }
        self.title.sync(tree);
        self.artist.sync(tree);
    }
}

pub struct PixelControl {
    pub root: NodeId,
    clock: Label,
    date: Label,
    cpu: Mini,
    memory: Mini,
    battery: Mini,
    links: Section,
    levels: Section,
    media_section: Section,
    rows: Vec<Row>,
    volume: Meter,
    brightness: Meter,
    media: Media,
    footer_rule: NodeId,
    footer: Vec<Button>,
    data: PanelData,
    width: f32,
    height: f32,
}

impl PixelControl {
    pub fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        data: &PanelData,
    ) -> Self {
        let root = tree.add(parent, Node::new(0.0, 0.0, 0.0, 0.0));
        let clock = label(tree, engine, root, "", BIG * 2.0, theme::text());
        let date = label(tree, engine, root, "", SMALL, theme::muted());
        let cpu = Mini::new(tree, engine, root, "cpu");
        let memory = Mini::new(tree, engine, root, "mem");
        let battery = Mini::new(tree, engine, root, "pwr");
        let links = Section::new(tree, engine, root, "links");
        let levels = Section::new(tree, engine, root, "levels");
        let media_section = Section::new(tree, engine, root, "signal");
        let rows = [
            Switch::Wifi,
            Switch::Bluetooth,
            Switch::Vpn,
            Switch::Awake,
            Switch::Dnd,
            Switch::Mic,
        ]
        .into_iter()
        .map(|kind| Row::new(tree, input, engine, root, kind))
        .collect();
        let volume = Meter::new(tree, input, engine, root, Kind::Volume);
        let brightness = Meter::new(tree, input, engine, root, Kind::Brightness);
        let media = Media::new(tree, input, engine, root);
        let footer_rule = rect(tree, root, theme::line(), 0.0);
        let footer = [
            (
                "[msg]",
                theme::text(),
                Tap::Toggle("notifications"),
                "Super + N",
            ),
            (
                "[clip]",
                theme::text(),
                Tap::Toggle("clipboard"),
                "Super + C",
            ),
            ("[shot]", theme::text(), Tap::Run("screenshot"), "Print"),
            (
                "[wall]",
                theme::text(),
                Tap::Toggle("wallpapers"),
                "Super + B",
            ),
            (
                "[lock]",
                theme::text(),
                Tap::Run("lock"),
                "Super + Ctrl + L",
            ),
            ("[zzz]", theme::text(), Tap::Suspend, ""),
            ("[kill]", theme::red(), Tap::Toggle("power"), ""),
        ]
        .into_iter()
        .map(|(text, ink, tap, hint)| Button::new(tree, input, engine, root, text, ink, tap, hint))
        .collect();
        let mut panel = Self {
            root,
            clock,
            date,
            cpu,
            memory,
            battery,
            links,
            levels,
            media_section,
            rows,
            volume,
            brightness,
            media,
            footer_rule,
            footer,
            data: PanelData::default(),
            width: 0.0,
            height: 0.0,
        };
        panel.sync(tree, engine, data, 0.0);
        panel
    }

    pub fn areas(&self) -> Vec<AreaId> {
        let mut areas: Vec<AreaId> = self.rows.iter().map(|row| row.area).collect();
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
        self.clock
            .set_spec(engine, spec(&data.time, BIG * 2.0, theme::text()));
        self.date.set_spec(
            engine,
            spec(&data.date.replace(',', ""), SMALL, theme::muted()),
        );
        let cpu = data.resources.cpu.unwrap_or(0) as f64;
        self.cpu.set(
            engine,
            cpu,
            &data
                .resources
                .cpu
                .map_or_else(|| "--".to_string(), |cpu| format!("{cpu}%")),
        );
        let memory = if data.resources.ram_total > 0.0 {
            data.resources.ram_used / data.resources.ram_total * 100.0
        } else {
            0.0
        };
        self.memory
            .set(engine, memory, &format!("{:.1}G", data.resources.ram_used));
        let (level, text) = data
            .power
            .battery
            .as_ref()
            .filter(|battery| battery.present)
            .map(|battery| {
                let level = battery.percentage.round().clamp(0.0, 100.0);
                (
                    level,
                    format!("{level}{}", if data.battery_plugged { "+" } else { "%" }),
                )
            })
            .unwrap_or((0.0, "n/a".to_string()));
        self.battery.set(engine, level, &text);
        for row in &mut self.rows {
            row.sync(engine, data);
        }
        self.volume.sync(engine, data);
        self.brightness.sync(engine, data);
        self.media.sync(tree, engine, data);
        for button in &mut self.footer {
            button.shown = match button.tap {
                Tap::Toggle("clipboard") => data.available.clipboard,
                Tap::Run("screenshot") => data.available.screenshot,
                _ => true,
            };
            if button.tap == Tap::Toggle("notifications") {
                let count = data.notifications.len();
                let text = if count > 0 && !data.dnd {
                    format!("[msg {:02}]", count.min(99))
                } else {
                    "[msg]".to_string()
                };
                button.set_text(engine, &text);
                button.hot = count > 0 && !data.dnd;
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
        let inner = width - PAD * 2.0;
        let mut y = PAD;
        let ch = self.clock.implicit_height().ceil();
        place(tree, &mut self.clock, PAD - 2.0, y - 4.0);
        let dh = self.date.implicit_height().ceil();
        place(tree, &mut self.date, PAD, y + ch - 2.0);
        let right = width - PAD;
        self.cpu.place(tree, right, y + 2.0);
        self.memory.place(tree, right, y + 16.0);
        self.battery.place(tree, right, y + 30.0);
        y += ch + dh + SECTION;
        self.links.place(tree, PAD, y, inner, true);
        y += SECTION + 2.0;
        let shown: Vec<usize> = (0..self.rows.len())
            .filter(|index| self.rows[*index].shown)
            .collect();
        for row in &mut self.rows {
            if !row.shown {
                tree.set_visible(row.root, false);
            }
        }
        for index in shown {
            self.rows[index].place(tree, PAD - 6.0, y, inner + 12.0);
            y += ROW + ROW_GAP;
        }
        y += SECTION - ROW_GAP;
        self.levels.place(tree, PAD, y, inner, true);
        y += SECTION;
        self.volume.place(tree, PAD, y, inner);
        y += METER;
        if self.brightness.shown {
            self.brightness.place(tree, PAD, y, inner);
            y += METER;
        } else {
            tree.set_visible(self.brightness.root, false);
        }
        y += SECTION - 4.0;
        self.media_section
            .place(tree, PAD, y, inner, self.media.shown);
        if self.media.shown {
            y += SECTION + 2.0;
            self.media.place(tree, PAD, y, inner);
        } else {
            tree.set_visible(self.media.root, false);
        }
        let footer_y = height - PAD - BUTTON;
        put(tree, self.footer_rule, PAD, footer_y - 10.0, inner, 1.0);
        let (left, right): (Vec<&mut Button>, Vec<&mut Button>) =
            self.footer.iter_mut().partition(|button| {
                matches!(
                    button.tap,
                    Tap::Toggle("notifications" | "clipboard" | "wallpapers")
                        | Tap::Run("screenshot")
                )
            });
        let mut x = PAD - 5.0;
        for button in left {
            if button.shown {
                button.place(tree, x, footer_y);
                x += button.width() + 2.0;
            } else {
                tree.set_visible(button.root, false);
            }
        }
        let mut x = width - PAD + 5.0;
        for button in right.into_iter().rev() {
            x -= button.width();
            button.place(tree, x, footer_y);
            x -= 2.0;
        }
    }

    pub fn tick(&mut self, tree: &mut Tree, input: &Input, _now: Millis) -> bool {
        for row in &mut self.rows {
            row.paint(tree, input);
        }
        self.volume.paint(tree, input);
        self.brightness.paint(tree, input);
        self.media.paint(tree, input);
        for button in &mut self.footer {
            button.paint(tree, input);
        }
        self.clock.sync(tree);
        self.date.sync(tree);
        for mini in [&self.cpu, &self.memory, &self.battery] {
            mini.sync(tree);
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
                    for meter in [&mut self.volume, &mut self.brightness] {
                        if area == meter.area {
                            meter.dragging = true;
                            if let Some(value) = meter.drag(tree, pointer.0, pointer.1) {
                                actions.push(meter.action(value));
                            }
                        }
                    }
                }
                InputEvent::Release(area, MouseButton::Left) => {
                    for meter in [&mut self.volume, &mut self.brightness] {
                        if area == meter.area && meter.dragging {
                            meter.dragging = false;
                            if let Some(value) = meter.drag(tree, pointer.0, pointer.1) {
                                actions.push(meter.action(value));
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
        for meter in [&mut self.volume, &mut self.brightness] {
            if meter.dragging
                && input.pressed(meter.area)
                && let Some(value) = meter.drag(tree, x, y)
            {
                actions.push(meter.action(value));
            }
        }
        actions
    }

    fn click(&self, area: AreaId, button: MouseButton) -> Option<PanelAction> {
        let right = button == MouseButton::Right;
        if let Some(row) = self.rows.iter().find(|row| row.area == area) {
            return row.action(right, &self.data);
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
                    width: button.width(),
                    height: BUTTON,
                });
            }
        }
        for meter in [&self.volume, &self.brightness] {
            if meter.shown && input.contains_mouse(meter.area) {
                return Some(TooltipSpot {
                    key: meter.area,
                    text: meter.hint.to_string(),
                    node: meter.root,
                    width: self.width - PAD * 2.0,
                    height: METER,
                });
            }
        }
        None
    }
}
