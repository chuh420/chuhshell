use platform::{
    Damage, Edges, InputRegion, KeyEvent, KeyboardMode, Layer, LayerConfig, OutputId, Platform,
    PointerKind, PopupPlacement, SurfaceId, keys,
};
use ui::{
    Canvas, Color, Node, NodeId, RectPaint, TextEngine, TransformOp, Tree,
    anim::{Easing, Millis, Tween},
    input::{AreaId, Buttons, Input, InputEvent, MouseArea},
};

use crate::{
    bar::TooltipTarget,
    dock::Edge,
    panels::{
        PanelAction, PanelData, audio::AudioPanel, battery::BatteryPanel,
        bluetooth::BluetoothPanel, calendar::CalendarPanel, clipboard::ClipboardPanel,
        control::ControlPanel, launcher::LauncherPanel, notifications::NotificationsPanel,
        power::PowerPanel, system::SystemPanel, themes::ThemesPanel, tray::TrayPanel,
        vpn::VpnPanel, wallpapers::WallpapersPanel, wifi::WifiPanel,
    },
    theme::{self, NORMAL, SLOW},
};

pub const ANCHORED: [&str; 10] = [
    "music",
    "wifi",
    "vpn",
    "bluetooth",
    "audio",
    "battery",
    "system",
    "tray",
    "calendar",
    "notifications",
];
pub const CENTERED: [&str; 5] = ["launcher", "wallpapers", "themes", "clipboard", "power"];
const MODULE: [&str; 9] = [
    "music",
    "wifi",
    "vpn",
    "bluetooth",
    "audio",
    "battery",
    "system",
    "calendar",
    "notifications",
];

const SPLIT: [&str; 1] = ["launcher"];
const DROP_MS: Millis = 420.0;
const FADE_MS: Millis = 160.0;
const FADE_SHIFT: f32 = 10.0;
const RULE_OPEN_MS: Millis = 440.0;
const RULE_CLOSE_MS: Millis = 200.0;
const RULE_SPLIT: f64 = 0.4;
const RULE_THICK: f32 = 1.5;
const MARGIN: f32 = 60.0;
const MEDIA_EXTRA: f64 = 100.0;
const SEED: f32 = 56.0;
const DIM_ANCHORED: Color = Color {
    r: 0x1d as f32 / 255.0,
    g: 0x20 as f32 / 255.0,
    b: 0x21 as f32 / 255.0,
    a: 0x18 as f32 / 255.0,
};
const DIM_DEFAULT: Color = Color {
    a: 0x60 as f32 / 255.0,
    ..DIM_ANCHORED
};

fn card_shadow() -> ui::Shadow {
    ui::Shadow {
        color: theme::shadow(0.55),
        blur: 30.0,
        offset: 10.0,
    }
}

fn plain() -> bool {
    crate::style::current().surfaces == crate::style::Surfaces::Plain
}

fn effect(
    phase: Reveal,
    reveal: f64,
    burst: &Tween<f32>,
    displayed: &str,
    now: Millis,
) -> Option<ui::Glitch> {
    if !glitched() {
        return None;
    }
    let seed = crate::cyber::hash(displayed);
    match phase {
        Reveal::Opening => crate::cyber::opening(reveal as f32, seed, now),
        Reveal::Closing => crate::cyber::closing(reveal as f32, seed, now),
        Reveal::Idle => None,
    }
    .or_else(|| {
        burst
            .is_running()
            .then(|| crate::cyber::burst(burst.value(), seed, now))
            .flatten()
    })
}

fn glitched() -> bool {
    crate::style::current().reveal == crate::style::Reveal::Glitch
}

fn ruled() -> bool {
    crate::style::current().reveal == crate::style::Reveal::Rule
}

fn out_cubic(t: f32) -> f32 {
    let rest = 1.0 - t.clamp(0.0, 1.0);
    1.0 - rest * rest * rest
}

fn rule_phases(reveal: f32) -> (f32, f32) {
    let split = RULE_SPLIT as f32;
    let line = out_cubic(reveal / split);
    let body = out_cubic((reveal - split) / (1.0 - split));
    (line, body)
}

pub fn panel_width(p: &str, available: f64) -> f64 {
    match p {
        "tray" => 293.0,
        "music" => 440.0,
        "wallpapers" | "themes" => 1000f64.min(available - 40.0),
        "launcher" | "clipboard" => 720.0,
        "control" if plain() => crate::panels::control_plain::WIDTH,
        "control" if crate::cyber::active() => crate::panels::control_pixel::WIDTH,
        "control" => 520.0,
        "power" => 640.0,
        _ => 468.0,
    }
}

pub fn panel_height(p: &str, available: f64, tray_tall: bool, wifi_prompt: bool) -> f64 {
    let value = match p {
        "battery" => 700.0,
        "system" => 800.0,
        "audio" => 492.0,
        "wifi" => {
            if wifi_prompt {
                820.0
            } else {
                680.0
            }
        }
        "bluetooth" => 600.0,
        "vpn" => 800.0,
        "tray" => {
            if tray_tall {
                460.0
            } else {
                220.0
            }
        }
        "wallpapers" => 700.0,
        "themes" => 780.0,
        "launcher" | "clipboard" => 650.0,
        "calendar" => 500.0,
        "music" => 520.0,
        "notifications" => 640.0,
        "power" => 290.0,
        "control" if plain() => crate::panels::control_plain::HEIGHT,
        "control" if crate::cyber::active() => crate::panels::control_pixel::HEIGHT,
        _ => 580.0,
    };
    (available - 70.0).min(value)
}

pub fn panel_place(p: &str, size: (f64, f64), screen: (f64, f64), anchor: f64) -> (f64, f64) {
    if CENTERED.contains(&p) {
        let middle = (screen.1 - size.1) / 2.0;
        let y = if p == "power" {
            middle - 20.0
        } else {
            130f64.min(middle)
        };
        return ((screen.0 - size.0) / 2.0, y);
    }
    let anchor = Some(anchor).filter(|anchor| ANCHORED.contains(&p) && *anchor != 0.0);
    crate::dock::panel(crate::dock::current(), size, screen, anchor)
}

pub fn layer_config(output: OutputId) -> LayerConfig {
    LayerConfig {
        namespace: "material-overlay".into(),
        layer: Layer::Overlay,
        anchor: Edges::ALL,
        margin_top: 0,
        margin_right: 0,
        margin_bottom: 0,
        margin_left: 0,
        width: 0,
        height: 0,
        exclusive_zone: -1,
        keyboard: KeyboardMode::Exclusive,
        input: InputRegion::Full,
        output: Some(output),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reveal {
    Idle,
    Opening,
    Closing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Swap {
    Idle,
    Out,
    In,
}

enum View {
    None,
    Control(Box<ControlPanel>),
    Notifications(Box<NotificationsPanel>),
    Tray(Box<TrayPanel>),
    Wifi(Box<WifiPanel>),
    Vpn(Box<VpnPanel>),
    Bluetooth(Box<BluetoothPanel>),
    Launcher(Box<LauncherPanel>),
    Clipboard(Box<ClipboardPanel>),
    Wallpapers(Box<WallpapersPanel>),
    Music(Box<crate::panels::music::MusicPanel>),
    Themes(Box<ThemesPanel>),
    Battery(Box<BatteryPanel>),
    Audio(Box<AudioPanel>),
    Power(Box<PowerPanel>),
    Calendar(Box<CalendarPanel>),
    System(Box<SystemPanel>),
}

pub struct Overlay {
    pub surface: Option<SurfaceId>,
    pub card_surface: Option<SurfaceId>,
    pub output: Option<OutputId>,
    pub keyboard: KeyboardMode,
    size: Option<(f32, f32)>,
    canvas: Option<Canvas>,
    origin: (i32, i32),
    full: bool,
    tree: Tree,
    input: Input,
    offset: NodeId,
    dim: NodeId,
    dim_area: AreaId,
    card: NodeId,
    content: NodeId,
    pub panel: String,
    pub anchor: f64,
    pub tray_tall: bool,
    pub wifi_prompt: bool,
    pub media: bool,
    last_now: Millis,
    queued: Vec<PanelAction>,
    pub displayed: String,
    content_panel: String,
    pending: String,
    reveal: f64,
    open: Tween<f64>,
    close: Tween<f64>,
    phase: Reveal,
    morph: bool,
    morph_arm: Option<Millis>,
    x: Tween<f32>,
    y: Tween<f32>,
    width: Tween<f32>,
    height: Tween<f32>,
    radius: Tween<f32>,
    dim_color: Tween<Color>,
    content_opacity: Tween<f32>,
    content_shift: Tween<f32>,
    cascade: Tween<f32>,
    swap: Swap,
    burst: Tween<f32>,
    frame: Option<crate::cyber::Frame>,
    glitching: bool,
    last_fx: Option<ui::Glitch>,
    tap: crate::cyber::Pulse,
    view: View,
    data: PanelData,
    last_dim: Option<[f32; 4]>,
    pointer: (f32, f32),
}

impl Overlay {
    pub fn new() -> Self {
        let mut tree = Tree::new();
        let mut input = Input::new();
        let root = tree.root();
        let offset = tree.add(root, Node::new(0.0, 0.0, 0.0, 0.0));
        let dim = tree.add(offset, Node::new(0.0, 0.0, 0.0, 0.0));
        let mut dim_mouse = MouseArea::new(dim);
        dim_mouse.hover = false;
        dim_mouse.cursor = platform::CursorShape::Default;
        dim_mouse.buttons = Buttons::LEFT;
        let dim_area = input.add(dim_mouse);
        let mut card_node = Node::rect(
            0.0,
            0.0,
            0.0,
            0.0,
            RectPaint {
                shadow: Some(card_shadow()),
                ..RectPaint::solid(theme::bg(), crate::style::current().card.radius).bordered(
                    crate::style::ink(crate::style::current().card.border_ink),
                    crate::style::current().card.border,
                )
            },
        );
        card_node.scale = crate::theme::scale();
        card_node.origin = Some((0.0, 0.0));
        let card = tree.add(offset, card_node);
        let mut card_mouse = MouseArea::new(card);
        card_mouse.hover = false;
        card_mouse.cursor = platform::CursorShape::Default;
        input.add(card_mouse);
        let content = tree.add(card, Node::new(0.0, 0.0, 0.0, 0.0));
        Self {
            surface: None,
            card_surface: None,
            output: None,
            keyboard: KeyboardMode::Exclusive,
            size: None,
            canvas: None,
            origin: (0, 0),
            full: true,
            tree,
            input,
            offset,
            dim,
            dim_area,
            card,
            content,
            panel: String::new(),
            anchor: 0.0,
            tray_tall: false,
            wifi_prompt: false,
            media: false,
            last_now: 0.0,
            queued: Vec::new(),
            displayed: String::new(),
            content_panel: String::new(),
            pending: String::new(),
            reveal: 0.0,
            open: Tween::new(0.0, 520.0, Easing::SPATIAL),
            close: Tween::new(0.0, 210.0, Easing::ACCELERATE),
            phase: Reveal::Idle,
            morph: false,
            morph_arm: None,
            x: Tween::new(0.0, 460.0, Easing::SPATIAL),
            y: Tween::new(0.0, 460.0, Easing::SPATIAL),
            width: Tween::new(0.0, 460.0, Easing::SPATIAL),
            height: Tween::new(0.0, 460.0, Easing::SPATIAL),
            radius: Tween::new(crate::style::current().card.radius, SLOW, Easing::Linear),
            dim_color: Tween::new(DIM_DEFAULT, NORMAL, Easing::Linear),
            content_opacity: Tween::new(1.0, 90.0, Easing::InQuad),
            content_shift: Tween::new(0.0, SLOW, Easing::OutCubic),
            cascade: Tween::new(1.0, 640.0, Easing::Linear),
            swap: Swap::Idle,
            burst: Tween::new(1.0, crate::cyber::BURST_MS, Easing::Linear),
            frame: None,
            glitching: false,
            last_fx: None,
            tap: crate::cyber::Pulse::new("tap"),
            view: View::None,
            data: PanelData::default(),
            last_dim: None,
            pointer: (0.0, 0.0),
        }
    }

    pub fn visible(&self) -> bool {
        !self.displayed.is_empty()
    }

    pub fn owns(&self, surface: SurfaceId) -> bool {
        self.surface == Some(surface)
    }

    pub fn attach(&mut self, surface: SurfaceId, card: Option<SurfaceId>, output: OutputId) {
        self.surface = Some(surface);
        self.card_surface = card;
        self.output = Some(output);
        self.keyboard = KeyboardMode::Exclusive;
        self.size = None;
        self.canvas = None;
        self.origin = (i32::MIN, i32::MIN);
        self.last_dim = None;
        self.full = true;
    }

    pub fn detach(&mut self) -> (Option<SurfaceId>, Option<SurfaceId>) {
        self.size = None;
        self.canvas = None;
        self.output = None;
        let leave = self.input.leave(&self.tree);
        drop(leave);
        (self.card_surface.take(), self.surface.take())
    }

    pub fn panel_changed(&mut self, engine: &mut TextEngine, panel: &str, now: Millis) {
        if self.panel == "tray"
            && panel != "tray"
            && let View::Tray(view) = &mut self.view
        {
            let actions = view.closing();
            self.queued.extend(actions);
        }
        self.panel = panel.to_string();
        if !panel.is_empty() {
            if self.phase == Reveal::Closing {
                self.close.stop();
                self.phase = Reveal::Idle;
            }
            let switching = !self.displayed.is_empty();
            let ruled = ruled();
            let glitched = glitched();
            self.morph = switching && !ruled && !glitched;
            if !switching || ruled || glitched {
                self.morph_arm = Some(now + 40.0);
            }
            if glitched && switching && self.content_panel != panel {
                self.swap = Swap::Idle;
                self.pending.clear();
                self.content_opacity.jump(1.0);
                self.content_shift.jump(0.0);
                self.set_content(engine, panel, now);
                if self.reveal >= 0.6 {
                    self.burst.start(now, 0.0, 1.0);
                }
            } else if ruled && switching && self.content_panel != panel {
                self.swap = Swap::Idle;
                self.pending.clear();
                self.content_opacity.jump(1.0);
                self.content_shift.jump(0.0);
                self.set_content(engine, panel, now);
                self.reveal = self.reveal.min(RULE_SPLIT);
            } else if switching && self.content_panel != panel {
                self.pending = panel.to_string();
                let current = self.content_opacity.value();
                self.content_opacity = Tween::new(current, 90.0, Easing::InQuad);
                self.content_opacity.start(now, current, 0.0);
                self.swap = Swap::Out;
            } else if !switching {
                self.swap = Swap::Idle;
                self.content_opacity.jump(1.0);
                self.content_shift.jump(0.0);
                self.set_content(engine, panel, now);
                self.cascade.start(now, 0.0, 1.0);
            }
            self.displayed = panel.to_string();
            let from = self.reveal;
            self.open = if glitched {
                Tween::new(
                    from,
                    crate::cyber::OPEN_MS * (1.0 - from).max(0.2),
                    Easing::Linear,
                )
            } else if ruled {
                Tween::new(from, RULE_OPEN_MS * (1.0 - from).max(0.2), Easing::Linear)
            } else if crate::style::current().reveal == crate::style::Reveal::Fade {
                Tween::new(from, FADE_MS, Easing::OutCubic)
            } else if SPLIT.contains(&panel) {
                Tween::new(from, DROP_MS, Easing::OutQuint)
            } else {
                Tween::new(from, 520.0, Easing::SPATIAL)
            };
            self.open.start(now, from, 1.0);
            self.phase = Reveal::Opening;
        } else {
            self.open.stop();
            let from = self.reveal;
            if glitched() {
                self.close =
                    Tween::new(from, crate::cyber::CLOSE_MS * from.max(0.2), Easing::Linear);
            } else if ruled() {
                self.close = Tween::new(from, RULE_CLOSE_MS * from.max(0.2), Easing::Linear);
            } else {
                self.close = Tween::new(from, 210.0, Easing::ACCELERATE);
            }
            self.close.start(now, from, 0.0);
            self.phase = Reveal::Closing;
        }
    }

    fn set_content(&mut self, engine: &mut TextEngine, name: &str, now: Millis) {
        if self.content_panel == name && !matches!(self.view, View::None) {
            return;
        }
        let old = std::mem::replace(&mut self.view, View::None);
        let (areas, root) = match old {
            View::Control(panel) => (panel.areas(), Some(panel.root())),
            View::Notifications(panel) => (panel.areas(), Some(panel.root)),
            View::Tray(panel) => (panel.areas(), Some(panel.root)),
            View::Wifi(panel) => (panel.areas(), Some(panel.root)),
            View::Vpn(panel) => (panel.areas(), Some(panel.root)),
            View::Bluetooth(panel) => (panel.areas(), Some(panel.root)),
            View::Launcher(panel) => (panel.areas(), Some(panel.root)),
            View::Clipboard(panel) => (panel.areas(), Some(panel.root)),
            View::Wallpapers(panel) => (panel.areas(), Some(panel.root)),
            View::Themes(panel) => (panel.areas(), Some(panel.root)),
            View::Battery(panel) => (panel.areas(), Some(panel.root)),
            View::Audio(panel) => (panel.areas(), Some(panel.root)),
            View::Power(panel) => (panel.areas(), Some(panel.root)),
            View::Calendar(panel) => (panel.areas(), Some(panel.root)),
            View::Music(panel) => (panel.areas(), Some(panel.root)),
            View::System(panel) => (panel.areas(), Some(panel.root)),
            View::None => (Vec::new(), None),
        };
        for area in areas {
            self.input.remove(area);
        }
        if let Some(root) = root {
            self.tree.remove(root);
        }
        self.content_panel = name.to_string();
        if name == "notifications" {
            let panel = NotificationsPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Notifications(Box::new(panel));
        } else if name == "wifi" {
            let panel = WifiPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Wifi(Box::new(panel));
        } else if name == "vpn" {
            let panel = VpnPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Vpn(Box::new(panel));
        } else if name == "bluetooth" {
            let panel = BluetoothPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Bluetooth(Box::new(panel));
        } else if name == "system" {
            let panel = SystemPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::System(Box::new(panel));
        } else if name == "battery" {
            let panel = BatteryPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Battery(Box::new(panel));
        } else if name == "audio" {
            let panel = AudioPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Audio(Box::new(panel));
        } else if name == "power" {
            let panel = PowerPanel::new(&mut self.tree, &mut self.input, engine, self.content);
            self.view = View::Power(Box::new(panel));
        } else if name == "music" {
            let panel = crate::panels::music::MusicPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Music(Box::new(panel));
        } else if name == "calendar" {
            let panel = CalendarPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
            );
            self.view = View::Calendar(Box::new(panel));
        } else if name == "wallpapers" {
            let panel = WallpapersPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Wallpapers(Box::new(panel));
        } else if name == "themes" {
            let panel = ThemesPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Themes(Box::new(panel));
        } else if name == "clipboard" {
            let panel = ClipboardPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Clipboard(Box::new(panel));
        } else if name == "launcher" {
            let panel = LauncherPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
                now,
            );
            self.view = View::Launcher(Box::new(panel));
        } else if name == "tray" {
            let (panel, actions) = TrayPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
            );
            self.queued.extend(actions);
            self.view = View::Tray(Box::new(panel));
        }
        if name == "control" {
            let mut panel = ControlPanel::new(
                &mut self.tree,
                &mut self.input,
                engine,
                self.content,
                &self.data,
            );
            panel.settle(&mut self.tree, &self.input);
            self.view = View::Control(Box::new(panel));
        }
    }

    pub fn retheme(&mut self, engine: &mut TextEngine, now: Millis) {
        self.tree.set_fill(self.card, theme::bg());
        self.tree.set_border(self.card, theme::line(), 1.0);
        if !matches!(self.view, View::None) {
            let walls = match &self.view {
                View::Wallpapers(panel) => Some(panel.view()),
                _ => None,
            };
            let themes = match &self.view {
                View::Themes(panel) => Some(panel.view()),
                _ => None,
            };
            let name = std::mem::take(&mut self.content_panel);
            self.set_content(engine, &name, now);
            if let (View::Wallpapers(panel), Some(view)) = (&mut self.view, walls) {
                panel.restore(&mut self.tree, &mut self.input, engine, view);
            }
            if let (View::Themes(panel), Some(view)) = (&mut self.view, themes) {
                panel.restore(view);
            }
        }
        self.tree.mark_all();
        self.full = true;
    }

    pub fn set_data(&mut self, engine: &mut TextEngine, data: &PanelData, now: Millis) {
        if self.data == *data {
            return;
        }
        self.data = data.clone();
        match &mut self.view {
            View::Control(panel) => panel.sync(&mut self.tree, engine, data, now),
            View::Notifications(panel) => {
                panel.sync(&mut self.tree, &mut self.input, engine, data, now)
            }
            View::Tray(panel) => {
                let actions = panel.sync(&mut self.tree, &mut self.input, engine, data);
                self.queued.extend(actions);
            }
            View::Wifi(panel) => panel.sync(&mut self.tree, &mut self.input, engine, data, now),
            View::Vpn(panel) => panel.sync(&mut self.tree, &mut self.input, engine, data, now),
            View::Bluetooth(panel) => {
                panel.sync(&mut self.tree, &mut self.input, engine, data, now)
            }
            View::Launcher(panel) => panel.sync(&mut self.tree, &mut self.input, engine, data, now),
            View::Clipboard(panel) => {
                panel.sync(&mut self.tree, &mut self.input, engine, data, now)
            }
            View::Wallpapers(panel) => panel.sync(&mut self.tree, &mut self.input, engine, data),
            View::Themes(panel) => panel.sync(&mut self.tree, &mut self.input, engine, data, now),
            View::Battery(panel) => panel.sync(engine, data, now),
            View::Audio(panel) => panel.sync(&mut self.tree, &mut self.input, engine, data, now),
            View::Calendar(panel) => panel.sync(engine, data),
            View::Music(panel) => panel.sync(&mut self.tree, engine, data, now),
            View::System(panel) => panel.sync(&mut self.tree, &mut self.input, engine, data, now),
            View::Power(_) => {}
            View::None => {}
        }
    }

    pub fn set_app_icons(
        &mut self,
        icons: &std::collections::HashMap<String, crate::panels::AppIcon>,
    ) {
        if let View::Launcher(panel) = &mut self.view {
            panel.set_icons(&mut self.tree, icons);
        }
    }

    pub fn set_clip_thumbs(
        &mut self,
        thumbs: &std::collections::HashMap<String, Option<std::sync::Arc<ui::tiny_skia::Pixmap>>>,
    ) {
        let now = self.last_now;
        if let View::Clipboard(panel) = &mut self.view {
            panel.set_thumbs(&mut self.tree, thumbs, now);
        }
    }

    pub fn set_wall_pixmaps(
        &mut self,
        pixmaps: &std::collections::HashMap<String, Option<std::sync::Arc<ui::tiny_skia::Pixmap>>>,
    ) {
        let now = self.last_now;
        match &mut self.view {
            View::Wallpapers(panel) => panel.set_pixmaps(&mut self.tree, pixmaps, now),
            View::Themes(panel) => panel.set_pixmaps(&mut self.tree, pixmaps, now),
            _ => {}
        }
    }

    pub fn preview_pixmap_requests(&self) -> Vec<(String, u32, u32)> {
        match &self.view {
            View::Wallpapers(panel) => panel.pixmap_requests(),
            View::Themes(panel) => panel.pixmap_requests(),
            _ => Vec::new(),
        }
    }

    pub fn canvas_origin(&self) -> (i32, i32) {
        self.origin
    }

    pub fn clip_thumb_requests(&self) -> Vec<(String, String)> {
        match &self.view {
            View::Clipboard(panel) => panel.thumb_requests(),
            _ => Vec::new(),
        }
    }

    pub fn app_icon_requests(&self) -> Vec<(String, String)> {
        match &self.view {
            View::Launcher(panel) => panel.icon_requests(),
            _ => Vec::new(),
        }
    }

    pub fn set_icons(
        &mut self,
        icons: &std::collections::HashMap<u32, Option<std::sync::Arc<ui::tiny_skia::Pixmap>>>,
    ) {
        if let View::Notifications(panel) = &mut self.view {
            panel.set_icons(&mut self.tree, icons);
        }
    }

    pub fn icon_requests(&self) -> Vec<(u32, u32)> {
        match &self.view {
            View::Notifications(panel) => panel.icon_requests(),
            _ => Vec::new(),
        }
    }

    pub fn configure(&mut self, width: u32, height: u32) {
        self.size = Some((width as f32, height as f32));
        self.full = true;
    }

    pub fn next_deadline(&self) -> Option<Millis> {
        let blink = match &self.view {
            View::Wifi(panel) => panel.next_deadline(self.last_now),
            View::Vpn(panel) => panel.next_deadline(self.last_now),
            View::Bluetooth(panel) => panel.next_deadline(self.last_now),
            View::Launcher(panel) => panel.next_deadline(self.last_now),
            View::Clipboard(panel) => panel.next_deadline(self.last_now),
            View::Wallpapers(panel) => panel.next_deadline(self.last_now),
            _ => None,
        };
        [self.morph_arm, blink]
            .into_iter()
            .flatten()
            .reduce(f64::min)
    }

    pub fn set_now(&mut self, now: Millis) {
        self.last_now = now;
    }

    pub fn finished(&self) -> bool {
        self.displayed.is_empty() && self.phase == Reveal::Idle
    }

    fn tick(&mut self, engine: &mut TextEngine, now: Millis) -> bool {
        let mut running = false;
        if let Some(at) = self.morph_arm
            && at <= now
        {
            self.morph_arm = None;
            if !self.displayed.is_empty() {
                self.morph = true;
            }
        }
        match self.phase {
            Reveal::Opening => {
                running |= self.open.tick(now);
                self.reveal = self.open.value();
                if !self.open.is_running() {
                    self.phase = Reveal::Idle;
                }
            }
            Reveal::Closing => {
                running |= self.close.tick(now);
                self.reveal = self.close.value();
                if !self.close.is_running() {
                    self.phase = Reveal::Idle;
                    self.morph = false;
                    self.displayed.clear();
                    self.set_content(engine, "", now);
                    self.content_panel.clear();
                }
            }
            Reveal::Idle => {}
        }
        match self.swap {
            Swap::Out => {
                running = true;
                self.content_opacity.tick(now);
                if !self.content_opacity.is_running() {
                    let pending = std::mem::take(&mut self.pending);
                    self.set_content(engine, &pending, now);
                    self.content_opacity = Tween::new(0.0, NORMAL, Easing::OutCubic);
                    self.content_opacity.start(now, 0.0, 1.0);
                    self.content_shift = Tween::new(8.0, SLOW, Easing::OutCubic);
                    self.content_shift.start(now, 8.0, 0.0);
                    self.cascade.start(now, 0.15, 1.0);
                    self.swap = Swap::In;
                }
            }
            Swap::In => {
                running = true;
                self.content_opacity.tick(now);
                self.content_shift.tick(now);
                if !self.content_opacity.is_running() && !self.content_shift.is_running() {
                    self.swap = Swap::Idle;
                }
            }
            Swap::Idle => {}
        }
        running |= self.cascade.tick(now);
        running |= self.burst.tick(now);
        running
    }

    fn targets(&self) -> Option<(f32, f32, f32, f32)> {
        let (sw, sh) = self.size?;
        let kind = self.displayed.as_str();
        let vw = panel_width(kind, sw as f64);
        let mut vh = panel_height(kind, sh as f64, self.tray_tall, self.wifi_prompt);
        if kind == "control" && self.media {
            vh = (vh + MEDIA_EXTRA).min(sh as f64 - 70.0);
        }
        let (x, y) = panel_place(kind, (vw, vh), (sw as f64, sh as f64), self.anchor);
        Some((
            x as f32,
            y as f32,
            (vw / crate::theme::scale() as f64) as f32,
            (vh / crate::theme::scale() as f64) as f32,
        ))
    }

    fn update_card(&mut self, engine: &mut TextEngine, now: Millis) -> bool {
        let Some((tx, ty, tw, th)) = self.targets() else {
            return false;
        };
        let kind = self.displayed.clone();
        let card_style = crate::style::current().card;
        let radius = if ANCHORED.contains(&kind.as_str()) {
            card_style.anchored_radius
        } else {
            card_style.radius
        };
        let dim = if ANCHORED.contains(&kind.as_str()) {
            DIM_ANCHORED
        } else {
            DIM_DEFAULT
        };
        let dim = dim.with_alpha(dim.a * card_style.dim);
        self.dim_color.set_target(now, dim);
        if self.morph {
            self.x.set_target(now, tx);
            self.y.set_target(now, ty);
            self.width.set_target(now, tw);
            self.height.set_target(now, th);
            self.radius.set_target(now, radius);
        } else {
            self.x.jump(tx);
            self.y.jump(ty);
            self.width.jump(tw);
            self.height.jump(th);
            self.radius.jump(radius);
        }
        let mut running = self.x.tick(now);
        running |= self.y.tick(now);
        running |= self.width.tick(now);
        running |= self.height.tick(now);
        running |= self.radius.tick(now);
        running |= self.dim_color.tick(now);
        let (x, y, w, h) = (
            self.x.value(),
            self.y.value(),
            self.width.value(),
            self.height.value(),
        );
        let r = self.reveal as f32;
        let scale = crate::theme::scale();
        let anchored = ANCHORED.contains(&kind.as_str()) && self.anchor > 0.0;
        let centered = CENTERED.contains(&kind.as_str());
        let split = SPLIT.contains(&kind.as_str());
        let settled = (r - 1.0).abs() < 0.0005;
        let fade = crate::style::current().reveal == crate::style::Reveal::Fade;
        let rule = ruled();
        let glitch = glitched();
        let (line, body) = rule_phases(r);
        let edge = crate::dock::current();
        let area = crate::dock::Area { x, y, w, h };
        let (gx, gy, gw, gh, transforms) = if glitch {
            (x, y, w, h, Vec::new())
        } else if rule {
            let edge = if centered { Edge::Top } else { edge };
            let pivot = if anchored {
                crate::dock::pivot(edge, area, scale, self.anchor as f32)
            } else if centered {
                0.5
            } else {
                0.92
            };
            let (length, depth) = crate::dock::spread(edge, area);
            let grown = crate::dock::grow(
                edge,
                area,
                scale,
                length * line,
                (depth * body).max(RULE_THICK),
                pivot,
            );
            (grown.x, grown.y, grown.w, grown.h, Vec::new())
        } else if fade {
            (
                x,
                y,
                w,
                h,
                vec![crate::dock::toward(edge, FADE_SHIFT * (1.0 - r))],
            )
        } else if split {
            (
                x,
                y,
                w,
                h,
                vec![crate::dock::toward(
                    edge,
                    (crate::dock::clearance(edge, area, scale, self.size.unwrap_or_default())
                        + 16.0)
                        * (1.0 - r),
                )],
            )
        } else if centered {
            let zoom = 0.88 + 0.12 * r;
            (
                x,
                y,
                w,
                h,
                vec![
                    TransformOp::Translate {
                        x: 0.0,
                        y: 34.0 * (1.0 - r),
                    },
                    TransformOp::Scale {
                        x: zoom,
                        y: zoom,
                        origin_x: w / 2.0,
                        origin_y: h / 2.0,
                    },
                ],
            )
        } else {
            let pivot = if anchored {
                crate::dock::pivot(edge, area, scale, self.anchor as f32)
            } else {
                0.92
            };
            let (length, depth) = crate::dock::spread(edge, area);
            let seed = SEED.min(length);
            let grown = crate::dock::grow(
                edge,
                area,
                scale,
                seed + (length - seed) * r,
                (depth * r).max(0.0),
                pivot,
            );
            (grown.x, grown.y, grown.w, grown.h, Vec::new())
        };
        let tree = &mut self.tree;
        tree.set_pos(self.card, gx, gy);
        tree.set_size(self.card, gw, gh);
        tree.set_clip(
            self.card,
            !settled && !glitch && (rule || (!centered && !fade)),
        );
        tree.set_opacity(
            self.card,
            if glitch {
                if r > 0.0 { 1.0 } else { 0.0 }
            } else if rule {
                if line > 0.0 { 1.0 } else { 0.0 }
            } else if fade {
                r
            } else {
                (r * 3.0).clamp(0.0, 1.0)
            },
        );
        tree.set_transforms(self.card, &transforms);
        tree.set_radius(self.card, self.radius.value());
        if split || glitch {
            tree.set_fill(self.card, Color::TRANSPARENT);
            tree.set_border(self.card, Color::TRANSPARENT, 0.0);
            tree.set_shadow(self.card, None);
        } else if rule && body <= 0.0 {
            tree.set_fill(self.card, theme::text());
            tree.set_border(self.card, Color::TRANSPARENT, 0.0);
            tree.set_shadow(self.card, None);
        } else if rule {
            tree.set_fill(self.card, theme::bg());
            tree.set_border(
                self.card,
                theme::text().lerp(crate::style::ink(card_style.border_ink), body),
                card_style.border,
            );
            tree.set_shadow(self.card, None);
        } else {
            tree.set_fill(self.card, theme::bg());
            tree.set_border(
                self.card,
                crate::style::ink(card_style.border_ink),
                card_style.border,
            );
            tree.set_shadow(self.card, Some(card_shadow()));
        }
        if glitch && !split {
            if self.frame.is_none() {
                let frame = crate::cyber::Frame::new(tree, engine, self.card);
                tree.lower(frame.root);
                self.frame = Some(frame);
            }
            if let Some(frame) = self.frame.as_mut() {
                frame.set_visible(tree, true);
                frame.set_name(tree, engine, &kind);
                frame.layout(tree, w, h);
            }
        } else if let Some(frame) = self.frame.as_ref() {
            frame.set_visible(tree, false);
        }
        let shift = (gx - x) / scale;
        let rise = (gy - y) / scale;
        let module = MODULE.contains(&self.content_panel.as_str());
        let margin =
            if split || ((plain() || crate::cyber::active()) && self.content_panel == "control") {
                0.0
            } else if module {
                24.0
            } else if self.content_panel == "launcher" || self.content_panel == "clipboard" {
                32.0
            } else {
                28.0
            } / crate::theme::scale();
        let cw = w - margin * 2.0;
        let ch = h - margin * 2.0;
        tree.set_pos(self.content, margin - shift, margin - rise);
        tree.set_size(self.content, cw, ch);
        let reveal_opacity = if rule {
            (body * 1.6).clamp(0.0, 1.0)
        } else {
            1.0
        };
        tree.set_opacity(self.content, self.content_opacity.value() * reveal_opacity);
        let cascade = self.cascade.value();
        let roots = tree
            .get(self.content)
            .map(|node| node.children().to_vec())
            .unwrap_or_default();
        for root in roots {
            tree.set_cascade(root, cascade);
        }
        tree.set_transforms(
            self.content,
            &[TransformOp::Translate {
                x: 0.0,
                y: self.content_shift.value(),
            }],
        );
        match &mut self.view {
            View::Control(panel) => panel.layout(tree, cw, ch),
            View::Notifications(panel) => panel.layout(tree, engine, cw, ch),
            View::Tray(panel) => panel.layout(tree, cw, ch),
            View::Wifi(panel) => panel.layout(tree, engine, cw, ch),
            View::Vpn(panel) => panel.layout(tree, engine, cw, ch),
            View::Bluetooth(panel) => panel.layout(tree, engine, cw, ch),
            View::Launcher(panel) => panel.layout(tree, engine, cw, ch),
            View::Clipboard(panel) => panel.layout(tree, engine, cw, ch),
            View::Wallpapers(panel) => panel.layout(tree, engine, cw, ch),
            View::Themes(panel) => panel.layout(tree, engine, cw, ch),
            View::Battery(panel) => panel.layout(tree, cw, ch),
            View::Audio(panel) => panel.layout(tree, cw, ch),
            View::Power(panel) => panel.layout(tree, cw, ch),
            View::Calendar(panel) => panel.layout(tree, engine, cw, ch),
            View::Music(panel) => panel.layout(tree, engine, cw, ch),
            View::System(panel) => panel.layout(tree, cw, ch),
            View::None => {}
        }
        running
    }

    fn step(
        &mut self,
        engine: &mut TextEngine,
        now: Millis,
        actions: &mut Vec<PanelAction>,
    ) -> Option<bool> {
        let (sw, sh) = self.size?;
        let mut running = self.tick(engine, now);
        if self.displayed.is_empty() && self.phase == Reveal::Idle {
            return None;
        }
        self.tree.set_size(self.dim, sw, sh);
        running |= self.update_card(engine, now);
        match &mut self.view {
            View::Control(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Notifications(panel) => {
                let (busy, more) = panel.tick(&mut self.tree, &self.input, now);
                running |= busy;
                actions.extend(more);
            }
            View::Tray(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Wifi(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Vpn(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Bluetooth(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Launcher(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Clipboard(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Wallpapers(panel) => {
                let (busy, more) = panel.tick(&mut self.tree, &mut self.input, engine, now);
                running |= busy;
                actions.extend(more);
            }
            View::Themes(panel) => {
                let (busy, more) = panel.tick(&mut self.tree, &mut self.input, now);
                running |= busy;
                actions.extend(more);
            }
            View::Battery(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Music(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Audio(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::Power(panel) => {
                let (busy, more) = panel.tick(&mut self.tree, &self.input, engine, now);
                running |= busy;
                actions.extend(more);
            }
            View::Calendar(panel) => {
                running |= panel.tick(&mut self.tree, &self.input, engine, now)
            }
            View::System(panel) => running |= panel.tick(&mut self.tree, &self.input, now),
            View::None => {}
        }
        let events = self.input.refresh(&self.tree);
        if events
            .iter()
            .any(|event| matches!(event, InputEvent::Click(..)))
        {
            self.tap.kick(now, 110.0, 0.3);
        }
        running |= self.tap.running();
        if !events.is_empty() {
            actions.extend(self.handle_events(engine, &events, now));
        }
        Some(running)
    }

    fn frame_rect(&self) -> Option<(i32, i32, u32, u32)> {
        let (sw, sh) = self.size?;
        let (tx, ty, tw, th) = self.targets()?;
        let current = (
            self.x.value(),
            self.y.value(),
            self.width.value() * crate::theme::scale(),
            self.height.value() * crate::theme::scale(),
        );
        let from = if self.x.is_running() || self.width.is_running() {
            (
                current.0.min(tx),
                current.1.min(ty),
                (current.0 + current.2).max(tx + tw * crate::theme::scale()),
                (current.1 + current.3).max(ty + th * crate::theme::scale()),
            )
        } else {
            (
                current.0,
                current.1,
                current.0 + current.2,
                current.1 + current.3,
            )
        };
        let left = (from.0 - MARGIN).floor().max(0.0);
        let top = (from.1 - MARGIN).floor().max(0.0);
        let right = (from.2 + MARGIN).ceil().min(sw);
        let bottom = (from.3 + MARGIN).ceil().min(sh);
        if right <= left || bottom <= top {
            return None;
        }
        Some((
            left as i32,
            top as i32,
            (right - left) as u32,
            (bottom - top) as u32,
        ))
    }

    pub fn draw(
        &mut self,
        platform: &mut Platform,
        engine: &mut TextEngine,
        now: Millis,
    ) -> Vec<PanelAction> {
        let mut actions = std::mem::take(&mut self.queued);
        let (Some(surface), Some(card_surface)) = (self.surface, self.card_surface) else {
            return actions;
        };
        let Some((sw, sh)) = self.size else {
            return actions;
        };
        let Some(mut running) = self.step(engine, now, &mut actions) else {
            return actions;
        };
        let _ = (sw, sh);
        running |= self.morph_arm.is_some();
        let mut presented = false;
        if let Some((ox, oy, cw, ch)) = self.frame_rect() {
            if self.origin != (ox, oy)
                || self
                    .canvas
                    .as_ref()
                    .is_none_or(|canvas| canvas.width() != cw || canvas.height() != ch)
            {
                platform.set_subsurface_geometry(card_surface, ox, oy, cw, ch);
                if self
                    .canvas
                    .as_ref()
                    .is_none_or(|canvas| canvas.width() != cw || canvas.height() != ch)
                {
                    self.canvas = Canvas::new(cw, ch);
                }
                self.origin = (ox, oy);
                self.tree.set_pos(self.offset, -ox as f32, -oy as f32);
                self.full = true;
            }
            if let Some(canvas) = self.canvas.as_mut() {
                let mut damage = self.tree.collect_damage();
                if self.full {
                    damage = Damage::full(canvas.width() as i32, canvas.height() as i32);
                }
                let fx = effect(self.phase, self.reveal, &self.burst, &self.displayed, now)
                    .or_else(|| match self.tap.effect(now) {
                        crate::cyber::Effect::Glitch(glitch) => Some(glitch),
                        _ => None,
                    });
                if let Some(fx) = fx {
                    running = true;
                    if !damage.is_empty() {
                        canvas.render(&mut self.tree, engine, &damage);
                    }
                    if !damage.is_empty() || self.last_fx != Some(fx) || !self.glitching {
                        let full = Damage::full(canvas.width() as i32, canvas.height() as i32);
                        presented =
                            platform.present(card_surface, canvas.glitched(&fx), &full, false);
                        self.last_fx = Some(fx);
                    }
                    self.glitching = true;
                } else {
                    if self.glitching {
                        self.glitching = false;
                        self.last_fx = None;
                        canvas.release_post();
                        damage = Damage::full(canvas.width() as i32, canvas.height() as i32);
                    }
                    if !damage.is_empty() {
                        canvas.render(&mut self.tree, engine, &damage);
                        presented = platform.present(card_surface, canvas.data(), &damage, false);
                        self.full = !presented;
                    }
                }
            }
        }
        let color = self.dim_color.value();
        let alpha = color.a * (self.reveal as f32).clamp(0.0, 1.0);
        let rgba = [color.r, color.g, color.b, alpha];
        if self.last_dim != Some(rgba) {
            if platform.set_solid(surface, rgba, running) {
                self.last_dim = Some(rgba);
            }
        } else if presented || running {
            platform.commit(surface, running);
        }
        actions
    }

    pub fn schedule(&self, platform: &mut Platform) {
        if let Some(surface) = self.surface {
            platform.schedule_frame(surface);
        }
    }

    fn handle_events(
        &mut self,
        engine: &mut TextEngine,
        events: &[InputEvent],
        now: Millis,
    ) -> Vec<PanelAction> {
        let mut actions = Vec::new();
        for event in events {
            if let InputEvent::Click(area, platform::MouseButton::Left) = event
                && *area == self.dim_area
            {
                actions.push(PanelAction::Close);
            }
        }
        let pointer = self.local(self.pointer);
        match &mut self.view {
            View::Control(panel) => actions.extend(panel.handle(&mut self.tree, events, pointer)),
            View::Notifications(panel) => {
                actions.extend(panel.handle(&self.tree, engine, events, pointer, now))
            }
            View::Tray(panel) => {
                actions.extend(panel.handle(&mut self.tree, &mut self.input, engine, events))
            }
            View::Wifi(panel) => actions.extend(panel.handle(
                &mut self.tree,
                &mut self.input,
                engine,
                events,
                pointer,
                now,
            )),
            View::Vpn(panel) => actions.extend(panel.handle(
                &mut self.tree,
                &mut self.input,
                engine,
                events,
                pointer,
                now,
            )),
            View::Bluetooth(panel) => actions.extend(panel.handle(
                &mut self.tree,
                &mut self.input,
                engine,
                events,
                pointer,
                now,
            )),
            View::Launcher(panel) => {
                actions.extend(panel.handle(&mut self.tree, engine, events, pointer, now))
            }
            View::Clipboard(panel) => {
                actions.extend(panel.handle(&mut self.tree, engine, events, pointer, now))
            }
            View::Wallpapers(panel) => {
                actions.extend(panel.handle(&mut self.tree, engine, events, pointer, now))
            }
            View::Themes(panel) => actions.extend(panel.handle(events, now)),
            View::Battery(panel) => actions.extend(panel.handle(&self.tree, events, pointer)),
            View::Music(panel) => actions.extend(panel.handle(&self.tree, events, pointer)),
            View::Audio(panel) => actions.extend(panel.handle(&self.tree, events, pointer)),
            View::Power(panel) => actions.extend(panel.handle(events, now)),
            View::Calendar(panel) => panel.handle(events, pointer, &self.tree, now),
            View::System(panel) => {
                actions.extend(panel.handle(&mut self.tree, &mut self.input, engine, events, now))
            }
            View::None => {}
        }
        actions
    }

    fn local(&self, point: (f32, f32)) -> (f32, f32) {
        (
            point.0 - self.origin.0 as f32,
            point.1 - self.origin.1 as f32,
        )
    }

    pub fn pointer(
        &mut self,
        kind: PointerKind,
        x: f32,
        y: f32,
        engine: &mut TextEngine,
        now: Millis,
    ) -> Vec<PanelAction> {
        self.pointer = (x, y);
        let (lx, ly) = self.local((x, y));
        let tree = &self.tree;
        let events = match kind {
            PointerKind::Enter | PointerKind::Motion => self.input.motion(tree, lx, ly),
            PointerKind::Leave => self.input.leave(tree),
            PointerKind::Press(button) => self.input.press(tree, button, lx, ly),
            PointerKind::Release(button) => self.input.release(tree, button, lx, ly),
            PointerKind::Wheel { y: delta, .. } => {
                if delta == 0 {
                    Vec::new()
                } else {
                    self.input.wheel(tree, lx, ly, delta)
                }
            }
        };
        let mut actions = Vec::new();
        if matches!(kind, PointerKind::Motion) {
            match &mut self.view {
                View::Control(panel) => {
                    actions.extend(panel.motion(&mut self.tree, &self.input, lx, ly))
                }
                View::Notifications(panel) => panel.motion(&self.input, lx),
                View::Wifi(panel) => panel.motion(&mut self.tree, engine, &self.input, lx, ly),
                View::Vpn(panel) => panel.motion(&mut self.tree, engine, &self.input, lx, ly),
                View::Bluetooth(panel) => panel.motion(&mut self.tree, engine, &self.input, lx, ly),
                View::Launcher(panel) => panel.motion(&mut self.tree, engine, &self.input, lx, ly),
                View::Clipboard(panel) => panel.motion(&mut self.tree, engine, &self.input, lx, ly),
                View::Battery(panel) => {
                    actions.extend(panel.motion(&self.tree, &self.input, lx, ly))
                }
                View::Audio(panel) => actions.extend(panel.motion(&self.tree, &self.input, lx, ly)),
                View::Calendar(panel) => panel.motion(&self.tree, &self.input, lx, ly),
                View::Music(panel) => panel.motion(&self.tree, &self.input, lx, ly),
                View::Wallpapers(panel) => {
                    panel.motion(&mut self.tree, engine, &self.input, lx, ly)
                }
                View::Tray(_) | View::Power(_) | View::System(_) | View::Themes(_) | View::None => {
                }
            }
        }
        actions.extend(self.handle_events(engine, &events, now));
        actions
    }

    pub fn key(&mut self, engine: &mut TextEngine, event: &KeyEvent) -> Vec<PanelAction> {
        if !event.pressed || self.panel.is_empty() {
            return Vec::new();
        }
        let now = self.last_now;
        let (consumed, actions) = match &mut self.view {
            View::Wifi(panel) => panel.key(&mut self.tree, engine, event, now),
            View::Vpn(panel) => panel.key(&mut self.tree, &mut self.input, engine, event, now),
            View::Bluetooth(panel) => {
                panel.key(&mut self.tree, &mut self.input, engine, event, now)
            }
            View::Launcher(panel) => panel.key(&mut self.tree, &mut self.input, engine, event, now),
            View::Clipboard(panel) => {
                panel.key(&mut self.tree, &mut self.input, engine, event, now)
            }
            View::Wallpapers(panel) => {
                panel.key(&mut self.tree, &mut self.input, engine, event, now)
            }
            View::Power(panel) => panel.key(event, now),
            View::Calendar(panel) => panel.key(event, now),
            View::Music(panel) => panel.key(event),
            View::Themes(panel) => panel.key(event),
            _ => (false, Vec::new()),
        };
        if consumed {
            return actions;
        }
        if event.keysym == keys::ESCAPE {
            return vec![PanelAction::Close];
        }
        match &mut self.view {
            View::Tray(panel) => panel.key(&mut self.tree, &mut self.input, engine, event.keysym),
            _ => Vec::new(),
        }
    }

    pub fn cursor(&self) -> platform::CursorShape {
        self.input.cursor()
    }

    pub fn tooltip(&self) -> Option<TooltipTarget> {
        let spot = match &self.view {
            View::Control(panel) => panel.tooltip(&self.input)?,
            View::Notifications(panel) => panel.tooltip(&self.input)?,
            View::Wifi(panel) => panel.tooltip(&self.input)?,
            View::Vpn(panel) => panel.tooltip(&self.input)?,
            View::Bluetooth(panel) => panel.tooltip(&self.input)?,
            View::Battery(panel) => panel.tooltip(&self.input)?,
            View::Music(panel) => panel.tooltip(&self.input)?,
            View::Audio(panel) => panel.tooltip(&self.input)?,
            View::System(panel) => panel.tooltip(&self.input)?,
            View::Tray(_)
            | View::Power(_)
            | View::Calendar(_)
            | View::Launcher(_)
            | View::Clipboard(_)
            | View::Wallpapers(_)
            | View::Themes(_)
            | View::None => return None,
        };
        let transform = self.tree.device_transform(spot.node);
        let mut origin = ui::tiny_skia::Point::from_xy(0.0, 0.0);
        transform.map_point(&mut origin);
        Some(TooltipTarget {
            key: spot.key,
            text: spot.text,
            anchor: PopupPlacement {
                anchor_x: (origin.x + self.origin.0 as f32).floor() as i32,
                anchor_y: (origin.y + self.origin.1 as f32).floor() as i32,
                anchor_width: spot.width.ceil() as i32,
                anchor_height: spot.height.ceil() as i32,
                width: 0,
                height: 0,
            },
        })
    }
}

#[cfg(test)]
impl Overlay {
    pub(crate) fn preview(
        &mut self,
        engine: &mut TextEngine,
        panel: &str,
        data: &PanelData,
        size: (f32, f32),
        until: Millis,
    ) -> Option<(Vec<u8>, u32, u32)> {
        self.size = Some(size);
        self.media = data.media.is_some();
        self.set_data(engine, data, 0.0);
        self.panel_changed(engine, panel, 0.0);
        let mut actions = Vec::new();
        let mut now = 0.0;
        while now <= until {
            self.last_now = now;
            self.step(engine, now, &mut actions);
            now += 16.0;
        }
        let (ox, oy, cw, ch) = self.frame_rect()?;
        self.tree.set_pos(self.offset, -ox as f32, -oy as f32);
        let mut canvas = Canvas::new(cw, ch)?;
        self.tree.collect_damage();
        canvas.render(&mut self.tree, engine, &Damage::full(cw as i32, ch as i32));
        if let Some(fx) = effect(self.phase, self.reveal, &self.burst, &self.displayed, until) {
            return Some((canvas.glitched(&fx).to_vec(), cw, ch));
        }
        Some((canvas.data().to_vec(), cw, ch))
    }

    #[cfg(test)]
    pub(crate) fn frame_cost(
        engine: &mut TextEngine,
        panel: &str,
        data: &PanelData,
        size: (f32, f32),
    ) -> Option<(std::time::Duration, usize)> {
        let mut probe = Overlay::new();
        probe.preview(engine, panel, data, size, 1000.0)?;
        let (_, _, cw, ch) = probe.frame_rect()?;
        let mut overlay = Overlay::new();
        overlay.size = Some(size);
        overlay.media = data.media.is_some();
        overlay.set_data(engine, data, 0.0);
        overlay.panel_changed(engine, panel, 0.0);
        let mut canvas = Canvas::new(cw, ch)?;
        let mut actions = Vec::new();
        let mut frames = 0;
        let started = std::time::Instant::now();
        let mut now = 0.0;
        while now <= 1000.0 {
            overlay.last_now = now;
            overlay.step(engine, now, &mut actions);
            if let Some((ox, oy, _, _)) = overlay.frame_rect() {
                overlay.tree.set_pos(overlay.offset, -ox as f32, -oy as f32);
            }
            let damage = if frames == 0 {
                overlay.tree.collect_damage();
                Damage::full(cw as i32, ch as i32)
            } else {
                overlay.tree.collect_damage()
            };
            canvas.render(&mut overlay.tree, engine, &damage);
            if let Some(fx) = effect(
                overlay.phase,
                overlay.reveal,
                &overlay.burst,
                &overlay.displayed,
                now,
            ) {
                std::hint::black_box(canvas.glitched(&fx));
            }
            frames += 1;
            now += 16.0;
        }
        Some((started.elapsed(), frames))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_geometry_matches_qml() {
        let w = panel_width("control", 1920.0);
        let h = panel_height("control", 1080.0, false, false);
        assert_eq!((w, h), (520.0, 580.0));
        assert_eq!(
            panel_place("control", (w, h), (1920.0, 1080.0), 0.0),
            (1386.0, 58.0)
        );
    }

    #[test]
    fn anchored_panels_follow_anchor() {
        let place = |p, w, h, anchor| panel_place(p, (w, h), (1920.0, 1080.0), anchor);
        assert_eq!(place("audio", 468.0, 492.0, 1700.0).0, 1438.0);
        assert_eq!(place("audio", 468.0, 492.0, 100.0).0, 14.0);
        assert_eq!(place("launcher", 720.0, 650.0, 0.0), (600.0, 130.0));
        assert_eq!(place("power", 640.0, 290.0, 0.0), (640.0, 375.0));
    }
}
