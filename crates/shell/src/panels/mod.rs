pub mod audio;
pub mod battery;
pub mod bluetooth;
pub mod calendar;
pub mod clipboard;
pub mod control;
pub mod control_pixel;
pub mod control_plain;
pub mod kit;
pub mod launcher;
pub mod music;
pub mod notifications;
pub mod picker;
pub mod power;
pub mod system;
pub mod themes;
pub mod tray;
pub mod vpn;
pub mod wallpapers;
pub mod wifi;

use std::{collections::HashMap, sync::Arc};

use services::notifications::Notification;

use crate::card::CardAction;

use ui::{NodeId, input::AreaId};

#[derive(Clone, Debug, PartialEq)]
pub enum PanelAction {
    Toggle(&'static str),
    Run(&'static str),
    Suspend,
    ToggleMute,
    SetVolume(f64),
    SetBrightness(f64),
    ToggleKeepAwake,
    ToggleTheme,
    BluetoothPower,
    Close,
    ToggleDnd,
    ClearAll,
    Card(CardAction),
    TrayExpanded(bool),
    TrayLoadMenu,
    TrayActivate,
    TrayQuit,
    TrayEvent(i32, &'static str),
    Net(NetAction),
    Vpn(VpnAction),
    Launch(String),
    ToggleHidden(String),
    TogglePinned(String),
    Search(String),
    ClipCopy(String),
    ClipDelete(String),
    ClipWipe,
    WallPreviews(Vec<crate::wallctl::PreviewKey>),
    WallApply(String, f32, f32),
    WallRefresh,
    CursorApply(String),
    CursorAnimation,
    CursorColors,
    CursorSize,
    ThemeScheme(&'static str),
    ThemeAuto,
    ThemePalette(String),
    ThemeStyle(&'static str),
    BarEdge(crate::dock::Edge),
    CursorRefresh,
    CursorPixmaps,
    SetProfile(&'static str),
    SetMicVolume(f64),
    SetDefaultNode(u32),
    ToggleMic,
    Session(&'static str),
    Kill(i32, bool),
    Media(services::media::Command),
    Music(crate::musicctl::MusicCommand),
}

#[derive(Clone, Debug)]
pub enum AppIcon {
    Letter,
    Image(Option<Arc<ui::tiny_skia::Pixmap>>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum NetAction {
    Airplane(bool),
    WifiPower(bool),
    Scan,
    Connect(String),
    Disconnect,
    Forget(String),
    Autoconnect(String, bool),
    ConnectHidden(String),
    Password(String),
    Cancel,
    BtPower(bool),
    BtScan(bool),
    BtPair(String),
    BtDevice(String, &'static str),
    BtTrust(String, bool),
    BtRename(String, String),
    BtForget(String),
    BtProfile(i64, i64),
    BtReply(bool, String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum VpnAction {
    Fastest,
    Connect(services::vpn::Target),
    Disconnect,
    Reconnect,
    Refresh,
    Setting(String),
    Favorite(String),
    CopyIp(String),
}

#[derive(Clone, Debug, Default)]
pub struct Art(pub Option<Arc<ui::tiny_skia::Pixmap>>);

impl PartialEq for Art {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

pub struct TooltipSpot {
    pub key: AreaId,
    pub text: String,
    pub node: NodeId,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PanelData {
    pub available: crate::model::Availability,
    pub time: String,
    pub date: String,
    pub network_connected: bool,
    pub network_name: String,
    pub bluetooth_powered: bool,
    pub bluetooth_name: String,
    pub muted: bool,
    pub volume: u32,
    pub brightness: u32,
    pub keep_awake: bool,
    pub theme_auto: bool,
    pub theme_available: bool,
    pub theme_scheme: &'static str,
    pub theme_palette: String,
    pub theme_style: &'static str,
    pub bar_edge: crate::dock::Edge,
    pub theme_auto_preview: Option<crate::theme::Palette>,
    pub dnd: bool,
    pub notifications: Vec<Notification>,
    pub ages: HashMap<u32, String>,
    pub tray_title: String,
    pub tray_only_menu: bool,
    pub tray_serial: u64,
    pub tray_menu: Option<Vec<services::tray::MenuEntry>>,
    pub wifi: services::network::WifiState,
    pub wifi_details: Option<services::network::WifiDetails>,
    pub wifi_down: Vec<f64>,
    pub wifi_up: Vec<f64>,
    pub wifi_prompt: String,
    pub vpn: crate::vpnctl::VpnData,
    pub bluetooth: services::network::BluetoothState,
    pub bluetooth_profiles: HashMap<String, services::network::DeviceProfiles>,
    pub bluetooth_prompt: services::network::BluetoothPrompt,
    pub bluetooth_error: String,
    pub apps: Arc<Vec<services::apps::AppEntry>>,
    pub hidden: Vec<String>,
    pub pinned: Vec<String>,
    pub clipboard: Option<Arc<Vec<services::clipboard::ClipEntry>>>,
    pub wall: Arc<crate::wallctl::WallData>,
    pub previews: Arc<HashMap<crate::wallctl::PreviewKey, String>>,
    pub cursors: Arc<crate::cursorctl::CursorData>,
    pub power: services::upower::PowerState,
    pub battery_plugged: bool,
    pub battery_stats: Option<services::system::BatteryStats>,
    pub profiles: services::upower::Profiles,
    pub battery_history: Vec<crate::history::Point>,
    pub audio: services::audio::AudioState,
    pub resources: services::system::Resources,
    pub cpu_history: Vec<f64>,
    pub ram_history: Vec<f64>,
    pub system_detail: Option<services::system::Detail>,
    pub media: Option<services::media::Track>,
    pub media_art: Art,
    pub music: services::chuhtune::Status,
    pub music_art: Art,
}
