use std::sync::Arc;

use platform::{MouseButton, PopupPlacement};
use ui::{
    Color, Node, NodeId, Paint, RectPaint, TextEngine, TextSpec, Tree,
    anim::Millis,
    input::{AreaId, Buttons, Input, InputEvent, MouseArea},
    layout::center,
    widgets::Label,
};

use crate::{
    bar::{BarAction, TooltipTarget},
    model::{BarModel, battery_icon, bluetooth_shortcut, network_icon},
    theme,
};

const ITEM: f32 = 23.0;
const BOX: f32 = 21.0;
const PAD: f32 = 7.0;
const INNER: f32 = 6.0;
const GAP: f32 = 3.0;
const WORKSPACE_GAP: f32 = 4.0;
const GROUP: f32 = 10.0;
const EDGE: f32 = 10.0;
const MARK: f32 = 14.0;
const TEXT: f32 = 12.0;
const MONO: f32 = 11.5;
const ICON: f32 = 17.0;
const DOT: f32 = 5.0;
const TRAY: f32 = 16.0;
const LINES: usize = 6;
const CELL: f32 = 30.0;
const STACK_PAD: f32 = 3.0;
const SPLIT: f32 = 6.0;
const MARK_DEPTH: f32 = 1.0;
const MEDIA_MAX: f32 = 230.0;
const TURNED_MIN: f32 = 24.0;
const WORKSPACE_GROUP: usize = 0;
const WORKSPACE_STEP: f32 = WORKSPACE_GAP;
const CLOCK_GROUP: usize = 2;

fn pitch(label: &Label) -> f32 {
    label
        .spec()
        .spans
        .first()
        .map_or(TEXT, |span| span.size + 2.0)
        .round()
}

#[derive(Clone, Debug, PartialEq)]
enum Slot {
    Workspace(i32),
    Media,
    Clock,
    Tray(String),
    Cpu,
    Memory,
    Keyboard,
    Network,
    Vpn,
    Bluetooth,
    Audio,
    Battery,
    Paused,
    Bell,
    Control,
}

impl Slot {
    fn group(&self) -> usize {
        match self {
            Slot::Workspace(_) => 0,
            Slot::Media => 1,
            Slot::Clock => 2,
            Slot::Tray(_) => 3,
            Slot::Cpu | Slot::Memory => 4,
            Slot::Keyboard
            | Slot::Network
            | Slot::Vpn
            | Slot::Bluetooth
            | Slot::Audio
            | Slot::Battery => 5,
            Slot::Paused | Slot::Bell | Slot::Control => 6,
        }
    }
}

struct Part {
    text: String,
    color: Color,
    family: &'static str,
    size: f32,
}

impl Part {
    fn spec(self) -> TextSpec {
        TextSpec::plain(self.text, self.family, self.size, self.color)
    }
}

fn part(text: impl Into<String>, color: Color, family: &'static str, size: f32) -> Part {
    Part {
        text: text.into(),
        color,
        family,
        size,
    }
}

fn icon(text: &str, color: Color) -> Option<Part> {
    Some(part(text, color, theme::icons(), ICON))
}

fn mono(text: impl Into<String>, color: Color) -> Option<Part> {
    Some(part(text, color, theme::icons(), MONO))
}

fn words(text: impl Into<String>, color: Color) -> Option<Part> {
    Some(part(text, color, theme::font(), TEXT))
}

struct Item {
    slot: Slot,
    root: NodeId,
    area: AreaId,
    labels: [Label; LINES],
    turned: [f32; LINES],
    image: NodeId,
    dot: NodeId,
    shown: [bool; LINES],
    vertical: bool,
    width: f32,
    height: f32,
    visible: bool,
    hint: String,
    fill: Color,
    outline: Color,
}

impl Item {
    fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        slot: Slot,
    ) -> Self {
        let root = tree.add(
            parent,
            Node::rect(
                0.0,
                0.0,
                0.0,
                ITEM,
                RectPaint::solid(Color::TRANSPARENT, 0.0),
            ),
        );
        let mut mouse = MouseArea::new(root);
        mouse.buttons = Buttons::LEFT_RIGHT;
        mouse.wheel = matches!(slot, Slot::Audio | Slot::Tray(_));
        let area = input.add(mouse);
        let labels = std::array::from_fn(|_| {
            Label::new(
                tree,
                engine,
                root,
                TextSpec::plain("", theme::font(), TEXT, theme::text()),
            )
        });
        let image = tree.add(root, Node::new(0.0, 0.0, 0.0, 0.0));
        let dot = tree.add(
            root,
            Node::rect(0.0, 0.0, DOT, DOT, RectPaint::solid(theme::green(), 0.0)),
        );
        tree.set_visible(dot, false);
        Self {
            slot,
            root,
            area,
            labels,
            turned: [0.0; LINES],
            image,
            dot,
            shown: [false; LINES],
            vertical: crate::dock::vertical(),
            width: 0.0,
            height: ITEM,
            visible: true,
            hint: String::new(),
            fill: Color::TRANSPARENT,
            outline: Color::TRANSPARENT,
        }
    }

    fn remove(self, tree: &mut Tree, input: &mut Input) {
        input.remove(self.area);
        tree.remove(self.root);
    }

    fn set(&mut self, engine: &mut TextEngine, parts: [Option<Part>; 3]) {
        if self.vertical {
            self.set_column(engine, parts);
            return;
        }
        for (index, part) in parts.into_iter().enumerate() {
            self.shown[index] = part.as_ref().is_some_and(|part| !part.text.is_empty());
            if let Some(part) = part {
                self.labels[index].set_spec(
                    engine,
                    TextSpec::plain(part.text, part.family, part.size, part.color),
                );
            }
        }
        let content: f32 = self
            .labels
            .iter()
            .zip(self.shown)
            .filter(|(_, shown)| *shown)
            .map(|(label, _)| label.implicit_width().ceil())
            .sum();
        let count = self.shown.iter().filter(|shown| **shown).count() as f32;
        self.width = match self.slot {
            Slot::Workspace(_) => BOX,
            Slot::Tray(_) => TRAY + PAD * 2.0,
            _ => content + INNER * (count - 1.0).max(0.0) + PAD * 2.0,
        };
    }

    fn set_column(&mut self, engine: &mut TextEngine, parts: [Option<Part>; 3]) {
        let mut lines: Vec<Part> = Vec::new();
        for part in parts.into_iter().flatten() {
            if matches!(self.slot, Slot::Clock | Slot::Paused) {
                lines.extend(
                    crate::dock::words(&part.text)
                        .into_iter()
                        .map(|text| Part { text, ..part }),
                );
            } else if !part.text.is_empty() {
                lines.push(part);
            }
        }
        lines.truncate(LINES);
        self.shown = std::array::from_fn(|index| index < lines.len());
        for (label, part) in self.labels.iter_mut().zip(lines) {
            label.set_spec(engine, part.spec());
        }
        self.width = match self.slot {
            Slot::Workspace(_) => self.workspace_width(),
            _ => CELL,
        };
        self.height = match self.slot {
            Slot::Workspace(_) => self.workspace_height(),
            Slot::Media => ITEM,
            _ => (self.stack() + STACK_PAD * 2.0).max(ITEM),
        };
    }

    fn workspace_width(&self) -> f32 {
        BOX
    }

    fn workspace_height(&self) -> f32 {
        BOX
    }

    fn finish_column(&self, tree: &mut Tree) {
        if let Some(first) = self.labels.first() {
            let edge = (self.width + first.implicit_width().ceil()) / 2.0;
            tree.set_pos(self.dot, (edge - DOT / 2.0).round(), 3.0);
        }
    }

    fn stack(&self) -> f32 {
        self.labels
            .iter()
            .zip(self.shown)
            .filter(|(_, shown)| *shown)
            .map(|(label, _)| pitch(label))
            .sum()
    }

    fn fit(&mut self, room: f32) {
        let mut left = room.min(MEDIA_MAX);
        self.height = STACK_PAD * 2.0;
        for (index, label) in self.labels.iter().enumerate() {
            if !self.shown[index] {
                continue;
            }
            if index == 0 {
                self.height += pitch(label);
                left -= self.height;
                continue;
            }
            let whole = label.implicit_width().ceil();
            let length = whole.min(left - INNER);
            if length < whole.min(TURNED_MIN) {
                self.turned[index] = 0.0;
                continue;
            }
            self.turned[index] = length;
            self.height += INNER + length;
            left -= INNER + length;
        }
    }

    fn place_column(&mut self, tree: &mut Tree, at: f32, thickness: f32) {
        let x = center(thickness, self.width).round();
        let origin = (x, at.round());
        tree.set_visible(self.root, self.visible);
        tree.set_pos(self.root, origin.0, origin.1);
        tree.set_size(self.root, self.width, self.height);
        tree.set_pos(
            self.image,
            center(self.width, TRAY).round(),
            center(self.height, TRAY).round(),
        );
        let media = self.slot == Slot::Media;
        let mut y = if media {
            STACK_PAD
        } else {
            center(self.height, self.stack())
        };
        for (index, label) in self.labels.iter_mut().enumerate() {
            let turned = media && index > 0;
            let shown = self.shown[index] && (!turned || self.turned[index] > 0.0);
            tree.set_visible(label.node, shown);
            if !shown {
                continue;
            }
            if turned {
                y += INNER;
                let length = self.turned[index];
                crate::dock::place_turned(tree, label, origin, self.width / 2.0, y, length);
                y += length;
                continue;
            }
            let step = pitch(label);
            let (width, height) = (
                label.implicit_width().ceil(),
                label.implicit_height().ceil(),
            );
            let left = center(self.width, width).round();
            label.place(
                tree,
                left,
                (y + center(step, height)).round(),
                width,
                height,
            );
            y += step;
        }
        self.finish_column(tree);
    }

    fn set_image(&mut self, tree: &mut Tree, pixmap: Option<Arc<ui::tiny_skia::Pixmap>>) {
        if let Some(node) = tree.get_mut(self.image) {
            node.paint = pixmap.map_or(Paint::None, Paint::Image);
        }
        tree.set_pos(self.image, PAD, center(ITEM, TRAY));
        tree.set_size(self.image, TRAY, TRAY);
    }

    fn place(&mut self, tree: &mut Tree, x: f32, height: f32) {
        let item_height = if matches!(self.slot, Slot::Workspace(_)) {
            BOX
        } else {
            ITEM
        };
        tree.set_visible(self.root, self.visible);
        tree.set_pos(self.root, x.round(), center(height, item_height).round());
        tree.set_size(self.root, self.width, item_height);
        let mut at = if matches!(self.slot, Slot::Workspace(_)) {
            0.0
        } else {
            PAD
        };
        for (index, label) in self.labels.iter_mut().enumerate() {
            let shown = self.shown[index];
            tree.set_visible(label.node, shown);
            if !shown {
                continue;
            }
            let width = label.implicit_width().ceil();
            let label_height = label.implicit_height().ceil();
            let lx = if matches!(self.slot, Slot::Workspace(_)) {
                ((BOX - width) / 2.0).round()
            } else {
                at
            };
            label.place(
                tree,
                lx,
                center(item_height, label_height).round(),
                width,
                label_height,
            );
            at += width + INNER;
        }
        if let Some(first) = self.labels.first() {
            let width = first.implicit_width().ceil();
            tree.set_pos(self.dot, PAD + width - DOT / 2.0, 3.0);
        }
    }

    fn paint(&self, tree: &mut Tree, input: &Input, selected: bool) {
        let hovered = input.contains_mouse(self.area);
        let fill = if self.fill != Color::TRANSPARENT {
            self.fill
        } else if hovered || selected {
            theme::elevated()
        } else {
            Color::TRANSPARENT
        };
        tree.set_fill(self.root, fill);
        tree.set_border(
            self.root,
            self.outline,
            if self.outline == Color::TRANSPARENT {
                0.0
            } else {
                1.0
            },
        );
    }
}

pub struct PlainBar {
    pub tree: Tree,
    pub input: Input,
    body: NodeId,
    rule: NodeId,
    row: NodeId,
    marks: Vec<NodeId>,
    items: Vec<Item>,
    width: f32,
    height: f32,
    panel: String,
    media_idle: bool,
    media_chuhtune: bool,
}

const FIXED: [Slot; 13] = [
    Slot::Media,
    Slot::Clock,
    Slot::Cpu,
    Slot::Memory,
    Slot::Keyboard,
    Slot::Network,
    Slot::Vpn,
    Slot::Bluetooth,
    Slot::Audio,
    Slot::Battery,
    Slot::Paused,
    Slot::Bell,
    Slot::Control,
];

pub(crate) fn split_media(text: &str) -> (String, String) {
    match text.split_once(" · ") {
        Some((title, artist)) => (title.to_string(), artist.to_string()),
        None => (text.to_string(), String::new()),
    }
}

pub(crate) fn split_clock(text: &str) -> (String, String) {
    match text.rsplit_once('·') {
        Some((date, time)) => (
            time.trim().to_string(),
            date.trim().trim_end_matches(',').to_string(),
        ),
        None => (text.to_string(), String::new()),
    }
}

fn audio_icon(model: &BarModel) -> &'static str {
    if model.muted {
        "󰖁"
    } else if model.volume > 66 {
        "󰕾"
    } else if model.volume > 33 {
        "󰖀"
    } else {
        "󰕿"
    }
}

impl PlainBar {
    pub fn new(
        engine: &mut TextEngine,
        width: u32,
        height: u32,
        model: &BarModel,
        now: Millis,
    ) -> Self {
        let mut tree = Tree::new();
        let mut input = Input::new();
        let scale = theme::scale();
        let body_width = width as f32 / scale;
        let body_height = height as f32 / scale;
        let mut body = Node::rect(
            0.0,
            0.0,
            body_width,
            body_height,
            RectPaint::solid(theme::bg(), 0.0),
        );
        body.scale = scale;
        body.origin = Some((0.0, 0.0));
        let root = tree.root();
        let body = tree.add(root, body);
        let rule = tree.add(
            body,
            Node::rect(
                0.0,
                body_height - 1.0 / scale,
                body_width,
                1.0 / scale,
                RectPaint::solid(theme::line(), 0.0),
            ),
        );
        let row = tree.add(body, Node::new(0.0, 0.0, body_width, body_height));
        let marks = (0..6)
            .map(|_| {
                tree.add(
                    row,
                    Node::rect(0.0, 0.0, 1.0, MARK, RectPaint::solid(theme::line(), 0.0)),
                )
            })
            .collect();
        let items = FIXED
            .iter()
            .cloned()
            .map(|slot| Item::new(&mut tree, &mut input, engine, row, slot))
            .collect();
        let mut bar = Self {
            tree,
            input,
            body,
            rule,
            row,
            marks,
            items,
            width: body_width,
            height: body_height,
            panel: String::new(),
            media_idle: true,
            media_chuhtune: false,
        };
        bar.apply(engine, model, now, true);
        bar
    }

    fn item_mut(&mut self, slot: &Slot) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| &item.slot == slot)
    }

    fn sync_dynamic(&mut self, engine: &mut TextEngine, model: &BarModel) {
        let workspaces = crate::bar::workspace_ids(services::compositor::kind(), model);
        let tray: Vec<String> = model.tray.iter().map(|(key, _)| key.clone()).collect();
        let wanted: Vec<Slot> = workspaces
            .iter()
            .map(|id| Slot::Workspace(*id))
            .chain(tray.iter().cloned().map(Slot::Tray))
            .collect();
        let (dynamic, fixed): (Vec<Item>, Vec<Item>) = self
            .items
            .drain(..)
            .partition(|item| matches!(item.slot, Slot::Workspace(_) | Slot::Tray(_)));
        let mut kept = Vec::new();
        for item in dynamic {
            if wanted.contains(&item.slot) {
                kept.push(item);
            } else {
                item.remove(&mut self.tree, &mut self.input);
            }
        }
        for slot in &wanted {
            if !kept.iter().any(|item| &item.slot == slot) {
                kept.push(Item::new(
                    &mut self.tree,
                    &mut self.input,
                    engine,
                    self.row,
                    slot.clone(),
                ));
            }
        }
        kept.sort_by_key(|item| wanted.iter().position(|slot| *slot == item.slot));
        self.items = kept;
        self.items.extend(fixed);
        for (key, pixmap) in &model.tray {
            let slot = Slot::Tray(key.clone());
            let tree = &mut self.tree;
            if let Some(item) = self.items.iter_mut().find(|item| item.slot == slot) {
                item.set(engine, [None, None, None]);
                item.set_image(tree, pixmap.clone());
                item.hint = key.clone();
            }
        }
    }

    pub fn apply(
        &mut self,
        engine: &mut TextEngine,
        model: &BarModel,
        _now: Millis,
        _initial: bool,
    ) {
        self.panel = model.panel.clone();
        self.sync_dynamic(engine, model);
        let text = theme::text();
        let muted = theme::muted();
        for item in &mut self.items {
            item.fill = Color::TRANSPARENT;
            item.outline = Color::TRANSPARENT;
            if let Slot::Workspace(id) = item.slot {
                let active = id == model.active_workspace;
                let occupied = model.occupied.contains(&id);
                let color = if active {
                    theme::bg()
                } else if occupied {
                    text
                } else {
                    muted
                };
                item.set(engine, [mono(id.to_string(), color), None, None]);
                if active {
                    item.fill = text;
                } else if occupied {
                    item.outline = theme::line();
                }
                item.hint = format!("Super + {id}");
            }
        }
        self.media_idle = model.media.is_none();
        self.media_chuhtune = model.media_chuhtune;
        let (title, artist) = model
            .media
            .as_ref()
            .map(|(text, _)| split_media(text))
            .unwrap_or_default();
        let playing = model.media.as_ref().is_some_and(|(_, playing)| *playing);
        let (time, date) = split_clock(&model.clock);
        let cpu = model
            .cpu
            .map_or_else(|| "…".to_string(), |cpu| format!("{cpu}%"));
        let ram = format!("{:.1}G", model.ram_used);
        let (vpn_icon, vpn_color) = match model.vpn {
            crate::vpnctl::VpnState::On => ("󰕥", theme::green()),
            crate::vpnctl::VpnState::Connecting | crate::vpnctl::VpnState::Disconnecting => {
                ("󰞀", theme::yellow())
            }
            crate::vpnctl::VpnState::Off => ("󰦞", muted),
        };
        let bluetooth_icon = if !model.bluetooth_connected.is_empty() {
            "󰂱"
        } else if model.bluetooth_powered {
            "󰂯"
        } else {
            "󰂲"
        };
        let battery_color = if model.battery_level < 20 && !model.battery_plugged {
            theme::red()
        } else {
            text
        };
        let fixed: [(Slot, [Option<Part>; 3], bool, String); 13] = [
            (
                Slot::Media,
                [
                    icon(if playing { "󰝚" } else { "󰏤" }, muted),
                    words(title, text),
                    words(artist, muted),
                ],
                model.media.is_some(),
                String::new(),
            ),
            (
                Slot::Clock,
                [None, mono(time, text), words(date, muted)],
                true,
                String::new(),
            ),
            (
                Slot::Cpu,
                [icon("󰻠", muted), mono(cpu, text), None],
                true,
                String::new(),
            ),
            (
                Slot::Memory,
                [icon("󰍛", muted), mono(ram, text), None],
                true,
                String::new(),
            ),
            (
                Slot::Keyboard,
                [None, mono(model.keyboard_label.clone(), text), None],
                true,
                String::new(),
            ),
            (
                Slot::Network,
                [
                    icon(
                        network_icon(model),
                        if model.network_connected { text } else { muted },
                    ),
                    None,
                    None,
                ],
                model.available.wifi || model.network_connected,
                String::new(),
            ),
            (
                Slot::Vpn,
                [icon(vpn_icon, vpn_color), None, None],
                model.available.vpn,
                model.vpn_tooltip.clone(),
            ),
            (
                Slot::Bluetooth,
                [
                    icon(
                        bluetooth_icon,
                        if model.bluetooth_powered { text } else { muted },
                    ),
                    None,
                    None,
                ],
                model.available.bluetooth,
                bluetooth_shortcut(&model.bluetooth_connected),
            ),
            (
                Slot::Audio,
                [
                    icon(audio_icon(model), if model.muted { muted } else { text }),
                    mono(
                        if model.muted {
                            "mute".to_string()
                        } else {
                            format!("{}%", model.volume)
                        },
                        if model.muted { muted } else { text },
                    ),
                    None,
                ],
                true,
                String::new(),
            ),
            (
                Slot::Battery,
                [
                    icon(
                        battery_icon(model.battery_level, model.battery_plugged),
                        battery_color,
                    ),
                    mono(format!("{}%", model.battery_level), battery_color),
                    None,
                ],
                model.battery_present,
                String::new(),
            ),
            (
                Slot::Paused,
                [icon("󰏤", theme::yellow()), None, None],
                model.hotkeys_paused,
                "binds paused".into(),
            ),
            (
                Slot::Bell,
                [
                    icon(
                        if model.dnd { "󰂛" } else { "󰂚" },
                        if model.dnd { muted } else { text },
                    ),
                    None,
                    None,
                ],
                true,
                "Super + N".into(),
            ),
            (
                Slot::Control,
                [icon("󰘮", text), None, None],
                true,
                "Super + Space".into(),
            ),
        ];
        for (slot, parts, visible, hint) in fixed {
            if let Some(item) = self.item_mut(&slot) {
                item.set(engine, parts);
                item.visible = visible;
                item.hint = hint;
            }
        }
        let unread = model.unread_notifications > 0 && !model.dnd;
        let accent = theme::green();
        if let Some(item) = self.items.iter().find(|item| item.slot == Slot::Bell) {
            let dot = item.dot;
            self.tree.set_visible(dot, unread);
            self.tree.set_fill(dot, accent);
        }
        self.layout();
        self.paint();
    }

    fn layout_column(&mut self, thickness: f32) -> Vec<f32> {
        let tree = &mut self.tree;
        let mut marks: Vec<f32> = Vec::new();
        let shown = |items: &[Item], wanted: fn(usize) -> bool| -> Vec<usize> {
            (0..items.len())
                .filter(|index| items[*index].visible && wanted(items[*index].slot.group()))
                .collect()
        };
        let lead = shown(&self.items, |group| group < CLOCK_GROUP);
        let trail = shown(&self.items, |group| group > CLOCK_GROUP);
        let gap = |from: usize, to: usize| {
            if from == to {
                if from == WORKSPACE_GROUP {
                    WORKSPACE_STEP
                } else {
                    GAP
                }
            } else {
                SPLIT * 2.0 + MARK_DEPTH
            }
        };
        let mut total = 0.0;
        let mut last = None;
        for index in &trail {
            let group = self.items[*index].slot.group();
            total += last.map_or(0.0, |last| gap(last, group)) + self.items[*index].height;
            last = Some(group);
        }
        let start = self.height - EDGE - total;
        let clock = self
            .items
            .iter()
            .find(|item| item.slot == Slot::Clock)
            .map_or(0.0, |item| item.height);
        let middle = crate::dock::centered_between(self.height, clock, 0.0, start - SPLIT);
        let mut y = EDGE;
        let mut last = None;
        for index in lead {
            let item = &mut self.items[index];
            let group = item.slot.group();
            if let Some(previous) = last {
                let step = gap(previous, group);
                if previous != group {
                    marks.push(y + SPLIT);
                }
                y += step;
            }
            if item.slot == Slot::Media {
                item.fit(middle - SPLIT - y);
            }
            item.place_column(tree, y, thickness);
            y += item.height;
            last = Some(group);
        }
        let middle = middle.max(y + SPLIT);
        let mut y = start;
        let mut last = None;
        for index in trail {
            let item = &mut self.items[index];
            let group = item.slot.group();
            if let Some(previous) = last {
                if previous != group {
                    marks.push(y + SPLIT);
                }
                y += gap(previous, group);
            }
            item.place_column(tree, y, thickness);
            y += item.height;
            last = Some(group);
        }
        for item in &mut self.items {
            if item.slot == Slot::Clock {
                item.place_column(tree, middle, thickness);
            }
            if !item.visible {
                tree.set_visible(item.root, false);
            }
        }
        marks
    }

    fn place_rule(&mut self) {
        let line = 1.0 / theme::scale();
        let rule = crate::dock::inner(crate::dock::current(), self.width, self.height, line);
        self.tree.set_pos(self.rule, rule.x, rule.y);
        self.tree.set_size(self.rule, rule.w, rule.h);
    }

    fn layout(&mut self) {
        self.place_rule();
        if crate::dock::vertical() {
            let marks = self.layout_column(self.width);
            for (index, node) in self.marks.iter().enumerate() {
                let y = marks.get(index).copied();
                self.tree.set_visible(*node, y.is_some());
                if let Some(y) = y {
                    self.tree
                        .set_pos(*node, center(self.width, MARK).round(), y.round());
                    self.tree.set_size(*node, MARK, 1.0);
                }
            }
            return;
        }
        let height = self.height;
        let tree = &mut self.tree;
        let mut marks: Vec<f32> = Vec::new();
        let left: Vec<usize> = (0..self.items.len())
            .filter(|index| self.items[*index].visible && self.items[*index].slot.group() <= 1)
            .collect();
        let right: Vec<usize> = (0..self.items.len())
            .filter(|index| self.items[*index].visible && self.items[*index].slot.group() >= 3)
            .collect();
        let mut x = EDGE;
        let mut last_group = None;
        for index in left {
            let item = &mut self.items[index];
            let group = item.slot.group();
            if let Some(previous) = last_group {
                if previous != group {
                    x += GROUP;
                    marks.push(x);
                    x += 1.0 + GROUP;
                } else {
                    x += if group == 0 { WORKSPACE_GAP } else { GAP };
                }
            }
            item.place(tree, x, height);
            x += item.width;
            last_group = Some(group);
        }
        let total: f32 = {
            let mut width = 0.0;
            let mut last = None;
            for index in &right {
                let item = &self.items[*index];
                let group = item.slot.group();
                if let Some(previous) = last {
                    width += if previous != group {
                        GROUP * 2.0 + 1.0
                    } else {
                        GAP
                    };
                }
                width += item.width;
                last = Some(group);
            }
            width
        };
        let mut x = self.width - EDGE - total;
        let mut last_group = None;
        for index in right {
            let item = &mut self.items[index];
            let group = item.slot.group();
            if let Some(previous) = last_group {
                if previous != group {
                    x += GROUP;
                    marks.push(x);
                    x += 1.0 + GROUP;
                } else {
                    x += GAP;
                }
            }
            item.place(tree, x, height);
            x += item.width;
            last_group = Some(group);
        }
        for item in &mut self.items {
            if item.slot == Slot::Clock {
                let x = ((self.width - item.width) / 2.0).round();
                item.place(tree, x, height);
            }
            if !item.visible {
                tree.set_visible(item.root, false);
            }
        }
        for (index, node) in self.marks.iter().enumerate() {
            let x = marks.get(index).copied();
            tree.set_visible(*node, x.is_some());
            if let Some(x) = x {
                tree.set_pos(*node, x.round(), center(height, MARK));
            }
        }
        tree.set_size(self.body, self.width, self.height);
    }

    fn selected(&self, slot: &Slot) -> bool {
        let panel = match slot {
            Slot::Clock => "calendar",
            Slot::Media => "music",
            Slot::Cpu | Slot::Memory => "system",
            Slot::Network => "wifi",
            Slot::Vpn => "vpn",
            Slot::Bluetooth => "bluetooth",
            Slot::Audio => "audio",
            Slot::Battery => "battery",
            Slot::Bell => "notifications",
            Slot::Control => "control",
            _ => return false,
        };
        self.panel == panel
    }

    fn paint(&mut self) {
        for index in 0..self.items.len() {
            let selected = self.selected(&self.items[index].slot);
            let item = &self.items[index];
            item.paint(&mut self.tree, &self.input, selected);
        }
    }

    pub fn ring_bell(&mut self, _now: Millis) {}

    fn anchor(&self, area: AreaId) -> Option<f64> {
        crate::dock::anchor(&self.tree, self.input.node(area)?, crate::dock::side())
    }

    fn open(&self, panel: &'static str, area: AreaId) -> Option<BarAction> {
        Some(BarAction::Open {
            panel,
            anchor: self.anchor(area),
        })
    }

    fn click_action(&self, area: AreaId, button: MouseButton) -> Option<BarAction> {
        let right = button == MouseButton::Right;
        let item = self.items.iter().find(|item| item.area == area)?;
        match &item.slot {
            Slot::Workspace(id) => (!right).then_some(BarAction::Workspace(*id)),
            Slot::Tray(key) => Some(BarAction::Tray {
                key: key.clone(),
                right,
                anchor: self.anchor(area),
            }),
            Slot::Media => {
                if right {
                    (!self.media_idle).then_some(BarAction::Media(services::media::Command::Next))
                } else if self.media_idle || self.media_chuhtune {
                    self.open("music", area)
                } else {
                    Some(BarAction::Media(services::media::Command::Toggle))
                }
            }
            Slot::Clock => (!right).then(|| self.open("calendar", area)).flatten(),
            Slot::Cpu | Slot::Memory => self.open("system", area),
            Slot::Keyboard => Some(BarAction::KeyboardNext),
            Slot::Network => (!right).then(|| self.open("wifi", area)).flatten(),
            Slot::Vpn => {
                if right {
                    Some(BarAction::ToggleVpn)
                } else {
                    self.open("vpn", area)
                }
            }
            Slot::Bluetooth => (!right).then(|| self.open("bluetooth", area)).flatten(),
            Slot::Audio => {
                if right {
                    Some(BarAction::ToggleMute)
                } else {
                    self.open("audio", area)
                }
            }
            Slot::Battery => (!right).then(|| self.open("battery", area)).flatten(),
            Slot::Paused => None,
            Slot::Bell => {
                if right {
                    Some(BarAction::ToggleDnd)
                } else {
                    self.open("notifications", area)
                }
            }
            Slot::Control => (!right).then_some(BarAction::Open {
                panel: "control",
                anchor: None,
            }),
        }
    }

    pub fn handle(&mut self, events: &[InputEvent], _now: Millis) -> Vec<BarAction> {
        let mut actions = Vec::new();
        for event in events {
            match *event {
                InputEvent::Click(area, button) => {
                    if let Some(action) = self.click_action(area, button) {
                        actions.push(action);
                    }
                }
                InputEvent::Wheel(area, delta) => {
                    if let Some(item) = self.items.iter().find(|item| item.area == area) {
                        match &item.slot {
                            Slot::Audio => actions.push(BarAction::Volume(delta)),
                            Slot::Tray(key) => actions.push(BarAction::TrayScroll {
                                key: key.clone(),
                                delta,
                            }),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        self.paint();
        actions
    }

    pub fn tick(&mut self, _now: Millis) -> bool {
        self.paint();
        for item in &self.items {
            for label in &item.labels {
                label.sync(&mut self.tree);
            }
        }
        false
    }

    pub fn tooltip(&self) -> Option<TooltipTarget> {
        let item = self.items.iter().find(|item| {
            item.visible && !item.hint.is_empty() && self.input.contains_mouse(item.area)
        })?;
        let transform = self.tree.device_transform(item.root);
        let mut origin = ui::tiny_skia::Point::from_xy(0.0, 0.0);
        transform.map_point(&mut origin);
        let scale = theme::scale();
        Some(TooltipTarget {
            key: item.area,
            text: item.hint.clone(),
            anchor: PopupPlacement {
                anchor_x: origin.x.floor() as i32,
                anchor_y: origin.y.floor() as i32,
                anchor_width: (item.width * scale).ceil() as i32,
                anchor_height: (item.height * scale).ceil() as i32,
                width: 0,
                height: 0,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_and_clock_split() {
        assert_eq!(
            split_media("Midnight City · M83"),
            ("Midnight City".to_string(), "M83".to_string())
        );
        assert_eq!(split_media("Radio"), ("Radio".to_string(), String::new()));
        assert_eq!(
            split_clock("Sun, 20 Dec  ·  16:10"),
            ("16:10".to_string(), "Sun, 20 Dec".to_string())
        );
        assert_eq!(split_clock("16:10"), ("16:10".to_string(), String::new()));
    }
}
