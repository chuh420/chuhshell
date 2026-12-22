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
    bar_plain::{split_clock, split_media},
    dock::Edge,
    model::BarModel,
    theme,
};

const ITEM: f32 = 20.0;
const PAD: f32 = 6.0;
const INNER: f32 = 5.0;
const GAP: f32 = 2.0;
const GROUP: f32 = 9.0;
const EDGE: f32 = 8.0;
const SMALL: f32 = 9.0;
const TRAY: f32 = 15.0;
const EDGE_LINE: f32 = 2.0;
const LINES: usize = 6;
const CELL: f32 = 30.0;
const STACK_PAD: f32 = 3.0;
const SPLIT: f32 = 4.0;
const MARK_DEPTH: f32 = 10.0;
const MEDIA_MAX: f32 = 230.0;
const TURNED_MIN: f32 = 24.0;
const WORKSPACE_GROUP: usize = 1;
const WORKSPACE_STEP: f32 = GAP;
const CLOCK_GROUP: usize = 3;

fn pitch(label: &Label) -> f32 {
    let bars = label.text().starts_with('▂');
    SMALL + if bars { 4.0 } else { 1.0 }
}
const ARCH: [&str; 9] = [
    ".....#.....",
    "....###....",
    "....###....",
    "...#####...",
    "....####...",
    "..#######..",
    ".####.####.",
    ".###...###.",
    "###.....###",
];

fn dot() -> f32 {
    1.0 / theme::scale()
}

fn arch_runs() -> Vec<(usize, usize, usize)> {
    let mut runs = Vec::new();
    for (row, line) in ARCH.iter().enumerate() {
        let mut start = None;
        for (col, cell) in line.chars().chain(std::iter::once('.')).enumerate() {
            match (cell == '#', start) {
                (true, None) => start = Some(col),
                (false, Some(from)) => {
                    runs.push((row, from, col - from));
                    start = None;
                }
                _ => {}
            }
        }
    }
    runs
}
const WORKSPACE_BURST: Millis = 170.0;
const BELL_BURST: Millis = 300.0;

#[derive(Clone, Debug, PartialEq)]
enum Slot {
    Logo,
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
            Slot::Logo => 0,
            Slot::Workspace(_) => 1,
            Slot::Media => 2,
            Slot::Clock => 3,
            Slot::Tray(_) => 4,
            Slot::Cpu | Slot::Memory => 5,
            Slot::Keyboard
            | Slot::Network
            | Slot::Vpn
            | Slot::Bluetooth
            | Slot::Audio
            | Slot::Battery => 6,
            Slot::Paused | Slot::Bell | Slot::Control => 7,
        }
    }
}

struct Part {
    text: String,
    color: Color,
    size: f32,
}

impl Part {
    fn spec(self) -> TextSpec {
        TextSpec::plain(self.text, theme::font(), self.size, self.color)
    }
}

fn key(text: &str) -> Option<Part> {
    Some(Part {
        text: text.to_string(),
        color: theme::muted(),
        size: SMALL,
    })
}

fn value(text: impl Into<String>, color: Color) -> Option<Part> {
    Some(Part {
        text: text.into(),
        color,
        size: SMALL,
    })
}

struct Item {
    slot: Slot,
    root: NodeId,
    area: AreaId,
    labels: [Label; LINES],
    turned: [f32; LINES],
    image: NodeId,
    mark: NodeId,
    shown: [bool; LINES],
    vertical: bool,
    width: f32,
    height: f32,
    visible: bool,
    hint: String,
    fill: Color,
    ink_fill: bool,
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
                RectPaint::solid(Color::TRANSPARENT, 4.0),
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
                TextSpec::plain("", theme::font(), SMALL, theme::text()),
            )
        });
        let image = tree.add(root, Node::new(0.0, 0.0, 0.0, 0.0));
        let mark = tree.add(
            root,
            Node::rect(
                0.0,
                0.0,
                0.0,
                2.0,
                RectPaint::solid(crate::cyber::hot(), 0.0),
            ),
        );
        tree.set_visible(mark, false);
        Self {
            slot,
            root,
            area,
            labels,
            turned: [0.0; LINES],
            image,
            mark,
            shown: [false; LINES],
            vertical: crate::dock::vertical(),
            width: 0.0,
            height: ITEM,
            visible: true,
            hint: String::new(),
            fill: Color::TRANSPARENT,
            ink_fill: false,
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
                    TextSpec::plain(part.text, theme::font(), part.size, part.color),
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
            Slot::Tray(_) => TRAY + PAD * 2.0,
            Slot::Logo => ARCH[0].len() as f32 * dot() + PAD * 2.0,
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
        self.labels[0].implicit_width().ceil() + PAD * 2.0
    }

    fn workspace_height(&self) -> f32 {
        ITEM
    }

    fn finish_column(&self, tree: &mut Tree) {
        tree.set_pos(self.mark, PAD, self.height - 2.0);
        tree.set_size(self.mark, (self.width - PAD * 2.0).max(2.0), 2.0);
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
        tree.set_pos(self.image, PAD, center(ITEM, TRAY).round());
        tree.set_size(self.image, TRAY, TRAY);
    }

    fn place(&mut self, tree: &mut Tree, x: f32, height: f32) {
        tree.set_visible(self.root, self.visible);
        tree.set_pos(self.root, x.round(), center(height, ITEM).round());
        tree.set_size(self.root, self.width, ITEM);
        let mut at = PAD;
        for (index, label) in self.labels.iter_mut().enumerate() {
            let shown = self.shown[index];
            tree.set_visible(label.node, shown);
            if !shown {
                continue;
            }
            let width = label.implicit_width().ceil();
            let label_height = label.implicit_height().ceil();
            label.place(
                tree,
                at,
                center(ITEM, label_height).round(),
                width,
                label_height,
            );
            at += width + INNER;
        }
        tree.set_pos(self.mark, PAD, ITEM - 2.0);
        tree.set_size(self.mark, (self.width - PAD * 2.0).max(2.0), 2.0);
    }

    fn paint(&self, tree: &mut Tree, input: &Input, selected: bool) {
        let hovered = input.contains_mouse(self.area);
        let fill = if self.ink_fill {
            self.fill
        } else if hovered {
            theme::surface()
        } else {
            Color::TRANSPARENT
        };
        tree.set_fill(self.root, fill);
        tree.set_visible(self.mark, selected && !self.ink_fill);
    }
}

pub struct PixelBar {
    pub tree: Tree,
    pub input: Input,
    body: NodeId,
    edge: NodeId,
    notch: NodeId,
    logo: Vec<(NodeId, usize, usize, usize)>,
    row: NodeId,
    marks: Vec<Label>,
    items: Vec<Item>,
    width: f32,
    height: f32,
    panel: String,
    media_idle: bool,
    media_chuhtune: bool,
    active: i32,
    pub pulse: crate::cyber::Pulse,
}

const FIXED: [Slot; 14] = [
    Slot::Logo,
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

fn signal(model: &BarModel) -> &'static str {
    if !model.network_connected {
        return "--";
    }
    if !model.wifi_connected {
        return "ETH";
    }
    match model.wifi_strength {
        s if s > 75.0 => "▂▄▆█",
        s if s > 50.0 => "▂▄▆_",
        s if s > 25.0 => "▂▄__",
        _ => "▂___",
    }
}

fn short_date(date: &str) -> String {
    date.replace(',', "")
}

impl PixelBar {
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
        let edge = tree.add(
            body,
            Node::rect(0.0, 0.0, 0.0, 0.0, RectPaint::solid(theme::line(), 0.0)),
        );
        let notch = tree.add(
            body,
            Node::rect(
                0.0,
                0.0,
                0.0,
                0.0,
                RectPaint::solid(crate::cyber::hot(), 0.0),
            ),
        );
        let row = tree.add(body, Node::new(0.0, 0.0, body_width, body_height));
        let marks = (0..8)
            .map(|_| {
                Label::new(
                    &mut tree,
                    engine,
                    row,
                    TextSpec::plain("//", theme::font(), SMALL, theme::line()),
                )
            })
            .collect();
        let items: Vec<Item> = FIXED
            .iter()
            .cloned()
            .map(|slot| Item::new(&mut tree, &mut input, engine, row, slot))
            .collect();
        let logo_root = items
            .iter()
            .find(|item| item.slot == Slot::Logo)
            .map(|item| item.root);
        let logo = logo_root
            .map(|parent| {
                arch_runs()
                    .into_iter()
                    .map(|(line, col, len)| {
                        let node = tree.add(
                            parent,
                            Node::rect(
                                0.0,
                                0.0,
                                0.0,
                                0.0,
                                RectPaint::solid(crate::cyber::hot(), 0.0),
                            ),
                        );
                        (node, line, col, len)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut bar = Self {
            tree,
            input,
            body,
            edge,
            notch,
            logo,
            row,
            marks,
            items,
            width: body_width,
            height: body_height,
            panel: String::new(),
            media_idle: true,
            media_chuhtune: false,
            active: model.active_workspace,
            pulse: crate::cyber::Pulse::new("bar"),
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
        let mut items: Vec<Item> = Vec::new();
        let mut fixed = fixed.into_iter();
        if let Some(logo) = fixed.next() {
            items.push(logo);
        }
        items.extend(kept);
        items.extend(fixed);
        self.items = items;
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

    pub fn apply(&mut self, engine: &mut TextEngine, model: &BarModel, now: Millis, initial: bool) {
        self.panel = model.panel.clone();
        if !initial && model.active_workspace != self.active {
            self.pulse.kick(now, WORKSPACE_BURST, 0.45);
        }
        self.active = model.active_workspace;
        self.sync_dynamic(engine, model);
        let text = theme::text();
        let muted = theme::muted();
        let hot = crate::cyber::hot();
        for item in &mut self.items {
            item.fill = Color::TRANSPARENT;
            item.ink_fill = false;
            if let Slot::Workspace(id) = item.slot {
                let active = id == model.active_workspace;
                let occupied = model.occupied.contains(&id);
                let color = if active {
                    theme::bg()
                } else if occupied {
                    text
                } else {
                    theme::line()
                };
                item.set(engine, [value(format!("{id:02}"), color), None, None]);
                if active {
                    item.fill = hot;
                    item.ink_fill = true;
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
            .map_or_else(|| "--".to_string(), |cpu| format!("{cpu}%"));
        let ram = format!("{:.1}G", model.ram_used);
        let (vpn, vpn_color) = match model.vpn {
            crate::vpnctl::VpnState::On => ("ON", hot),
            crate::vpnctl::VpnState::Connecting | crate::vpnctl::VpnState::Disconnecting => {
                ("..", theme::yellow())
            }
            crate::vpnctl::VpnState::Off => ("OFF", muted),
        };
        let bluetooth = if !model.bluetooth_connected.is_empty() {
            ("LNK", text)
        } else if model.bluetooth_powered {
            ("ON", text)
        } else {
            ("OFF", muted)
        };
        let battery_color = if model.battery_level < 20 && !model.battery_plugged {
            theme::red()
        } else {
            text
        };
        let battery = if model.battery_plugged {
            format!("{}+", model.battery_level)
        } else {
            model.battery_level.to_string()
        };
        let unread = model.unread_notifications > 0 && !model.dnd;
        let bell = if model.dnd {
            ("MSG", "MUTE".to_string(), muted)
        } else if unread {
            (
                "MSG",
                format!("{:02}", model.unread_notifications.min(99)),
                hot,
            )
        } else {
            ("MSG", "00".to_string(), muted)
        };
        let fixed: [(Slot, [Option<Part>; 3], bool, String); 14] = [
            (Slot::Logo, [None, None, None], true, "Super + Space".into()),
            (
                Slot::Media,
                [
                    value(if playing { "►" } else { "||" }, hot),
                    value(title, text),
                    value(artist, muted),
                ],
                model.media.is_some(),
                String::new(),
            ),
            (
                Slot::Clock,
                [value(time, text), value(short_date(&date), muted), None],
                true,
                String::new(),
            ),
            (
                Slot::Cpu,
                [key("CPU"), value(cpu, text), None],
                true,
                String::new(),
            ),
            (
                Slot::Memory,
                [key("MEM"), value(ram, text), None],
                true,
                String::new(),
            ),
            (
                Slot::Keyboard,
                [key("KB"), value(model.keyboard_label.clone(), text), None],
                true,
                String::new(),
            ),
            (
                Slot::Network,
                [
                    key("NET"),
                    value(
                        signal(model),
                        if model.network_connected { text } else { muted },
                    ),
                    None,
                ],
                model.available.wifi || model.network_connected,
                String::new(),
            ),
            (
                Slot::Vpn,
                [key("VPN"), value(vpn, vpn_color), None],
                model.available.vpn,
                model.vpn_tooltip.clone(),
            ),
            (
                Slot::Bluetooth,
                [key("BT"), value(bluetooth.0, bluetooth.1), None],
                model.available.bluetooth,
                crate::model::bluetooth_shortcut(&model.bluetooth_connected),
            ),
            (
                Slot::Audio,
                [
                    key("VOL"),
                    value(
                        if model.muted {
                            "MUTE".to_string()
                        } else {
                            format!("{:02}", model.volume.min(99))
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
                [key("BAT"), value(battery, battery_color), None],
                model.battery_present,
                String::new(),
            ),
            (
                Slot::Paused,
                [value("BINDS OFF", theme::yellow()), None, None],
                model.hotkeys_paused,
                "binds paused".into(),
            ),
            (
                Slot::Bell,
                [key(bell.0), value(bell.1, bell.2), None],
                true,
                "Super + N".into(),
            ),
            (
                Slot::Control,
                [value("░▒▓", text), None, None],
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
                if previous != group && previous != 0 {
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

    fn layout(&mut self) {
        let edge = crate::dock::current();
        let line = crate::dock::inner(edge, self.width, self.height, EDGE_LINE);
        self.tree.set_pos(self.edge, line.x, line.y);
        self.tree.set_size(self.edge, line.w, line.h);
        self.tree.set_pos(
            self.row,
            if edge == Edge::Right { EDGE_LINE } else { 0.0 },
            if edge == Edge::Bottom { EDGE_LINE } else { 0.0 },
        );
        if edge.vertical() {
            let thickness = self.width - EDGE_LINE;
            let marks = self.layout_column(thickness);
            for (index, mark) in self.marks.iter_mut().enumerate() {
                let y = marks.get(index).copied();
                self.tree.set_visible(mark.node, y.is_some());
                if let Some(y) = y {
                    let (w, h) = (mark.implicit_width().ceil(), mark.implicit_height().ceil());
                    let top = (y + center(MARK_DEPTH, h)).round();
                    mark.place(&mut self.tree, center(thickness, w).round(), top, w, h);
                }
            }
        } else {
            self.layout_row();
        }
        self.place_notch(edge);
        self.place_logo();
    }

    fn place_notch(&mut self, edge: Edge) {
        let active = Slot::Workspace(self.active);
        let node = self
            .items
            .iter()
            .find(|item| item.slot == active && item.visible)
            .and_then(|item| self.tree.get(item.root));
        let Some((x, y, w, h)) = node.map(|node| (node.x, node.y, node.width, node.height)) else {
            self.tree.set_visible(self.notch, false);
            return;
        };
        let line = crate::dock::inner(edge, self.width, self.height, EDGE_LINE + 2.0);
        self.tree.set_visible(self.notch, true);
        if edge.vertical() {
            self.tree.set_pos(self.notch, line.x, y - 4.0);
            self.tree.set_size(self.notch, line.w, h + 8.0);
        } else {
            self.tree.set_pos(self.notch, x - 4.0, line.y);
            self.tree.set_size(self.notch, w + 8.0, line.h);
        }
    }

    fn place_logo(&mut self) {
        let unit = dot();
        let left = if crate::dock::vertical() {
            ((CELL - ARCH[0].len() as f32 * unit) / 2.0 / unit).floor() * unit
        } else {
            PAD
        };
        let top = ((ITEM - ARCH.len() as f32 * unit) / 2.0 / unit).floor() * unit;
        for (node, line, col, len) in &self.logo {
            self.tree
                .set_pos(*node, left + *col as f32 * unit, top + *line as f32 * unit);
            self.tree.set_size(*node, *len as f32 * unit, unit);
            self.tree.set_fill(*node, crate::cyber::hot());
        }
    }

    fn layout_row(&mut self) {
        let height = self.height;
        let bottom = height - EDGE_LINE;
        let tree = &mut self.tree;
        let mut marks: Vec<f32> = Vec::new();
        let left: Vec<usize> = (0..self.items.len())
            .filter(|index| self.items[*index].visible && self.items[*index].slot.group() <= 2)
            .collect();
        let right: Vec<usize> = (0..self.items.len())
            .filter(|index| self.items[*index].visible && self.items[*index].slot.group() >= 4)
            .collect();
        let mark_width = self
            .marks
            .first()
            .map_or(10.0, |mark| mark.implicit_width().ceil());
        let mut x = EDGE;
        let mut last_group = None;
        for index in left {
            let item = &mut self.items[index];
            let group = item.slot.group();
            if let Some(previous) = last_group {
                if previous != group {
                    if previous != 0 {
                        x += GROUP;
                        marks.push(x);
                        x += mark_width + GROUP;
                    } else {
                        x += GROUP;
                    }
                } else {
                    x += GAP;
                }
            }
            item.place(tree, x, bottom);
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
                        GROUP * 2.0 + mark_width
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
                    x += mark_width + GROUP;
                } else {
                    x += GAP;
                }
            }
            item.place(tree, x, bottom);
            x += item.width;
            last_group = Some(group);
        }
        for item in &mut self.items {
            if item.slot == Slot::Clock {
                let x = ((self.width - item.width) / 2.0).round();
                item.place(tree, x, bottom);
            }
            if !item.visible {
                tree.set_visible(item.root, false);
            }
        }
        for (index, mark) in self.marks.iter_mut().enumerate() {
            let x = marks.get(index).copied();
            tree.set_visible(mark.node, x.is_some());
            if let Some(x) = x {
                let w = mark.implicit_width().ceil();
                let h = mark.implicit_height().ceil();
                mark.place(tree, x.round(), center(bottom, h).round(), w, h);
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

    pub fn ring_bell(&mut self, now: Millis) {
        self.pulse.kick(now, BELL_BURST, 0.8);
    }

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
            Slot::Logo => (!right).then_some(BarAction::Open {
                panel: "launcher",
                anchor: None,
            }),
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
        self.pulse.running()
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
    fn arch_runs_cover_every_pixel() {
        let pixels: usize = ARCH
            .iter()
            .map(|line| line.chars().filter(|c| *c == '#').count())
            .sum();
        let covered: usize = arch_runs().iter().map(|(_, _, len)| len).sum();
        assert_eq!(pixels, covered);
        assert!(ARCH.iter().all(|line| line.len() == ARCH[0].len()));
    }

    #[test]
    fn signal_bars_follow_strength() {
        let mut model = BarModel::default();
        assert_eq!(signal(&model), "--");
        model.network_connected = true;
        assert_eq!(signal(&model), "ETH");
        model.wifi_connected = true;
        model.wifi_strength = 90.0;
        assert_eq!(signal(&model), "▂▄▆█");
        model.wifi_strength = 10.0;
        assert_eq!(signal(&model), "▂___");
    }
}
