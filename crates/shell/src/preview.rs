use std::path::PathBuf;

use platform::Damage;
use ui::Canvas;

use crate::{bar::Bar, model::BarModel, overlay::Overlay, panels::PanelData};

const BACKDROP: [u8; 3] = [0x5a, 0x55, 0x4c];

fn target() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("CHUHSHELL_PREVIEW_DIR")?);
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn save(dir: &std::path::Path, name: &str, data: &[u8], width: u32, height: u32) {
    let mut out = Vec::with_capacity(data.len());
    for pixel in data.as_chunks::<4>().0 {
        let alpha = pixel[3] as u32;
        for channel in 0..3 {
            let value = pixel[channel] as u32 + BACKDROP[channel] as u32 * (255 - alpha) / 255;
            out.push(value.min(255) as u8);
        }
        out.push(255);
    }
    if let Some(image) = image::RgbaImage::from_raw(width, height, out) {
        let _ = image.save(dir.join(format!("{name}.png")));
    }
}

fn bar_model() -> BarModel {
    BarModel {
        workspaces: vec![1, 2, 3, 4, 5],
        occupied: vec![1, 3],
        active_workspace: 1,
        cpu: Some(37),
        ram_used: 5.4,
        ram_total: 15.5,
        keyboard_label: "EN".into(),
        wifi_strength: 80.0,
        bluetooth_powered: true,
        volume: 48,
        battery_level: 76,
        battery_plugged: false,
        unread_notifications: 2,
        media: Some(("Midnight City · M83".into(), true)),
        clock: "Sat, 14 Nov  ·  22:49".into(),
        ..BarModel::placeholder()
    }
}

fn panel_data() -> PanelData {
    PanelData {
        time: "22:49".into(),
        date: "Saturday, 14 November".into(),
        network_connected: true,
        network_name: "home-5g".into(),
        bluetooth_powered: true,
        bluetooth_name: "train".into(),
        volume: 48,
        brightness: 80,
        keep_awake: true,
        media: Some(services::media::Track {
            player: "org.mpris.MediaPlayer2.mpv".into(),
            title: "Midnight City".into(),
            artist: "M83".into(),
            art: String::new(),
            playing: true,
            can_next: true,
            can_previous: false,
        }),
        music: services::chuhtune::Status {
            running: true,
            has_track: true,
            playing: true,
            position: 47.0,
            duration: 243.0,
            title: "Midnight City".into(),
            artist: "M83".into(),
            album: "Hurry Up, We're Dreaming".into(),
            liked: true,
            shuffle: true,
            repeat: "off".into(),
            volume: 0.7,
            cover: None,
            line: Some("waiting in a car, waiting for a ride in the dark".into()),
            window: false,
        },
        resources: services::system::Resources {
            cpu: Some(37),
            ram_used: 5.4,
            ram_total: 15.5,
        },
        cpu_history: (0..60)
            .map(|i| 20.0 + (i as f64 * 0.7).sin() * 15.0)
            .collect(),
        ram_history: (0..60)
            .map(|i| 35.0 + (i as f64 * 0.2).cos() * 4.0)
            .collect(),
        theme_available: true,
        theme_scheme: "tonal-spot",
        theme_palette: "gruvbox".into(),
        theme_style: crate::style::current().name,
        bar_edge: crate::dock::current(),
        cursors: std::sync::Arc::new(crate::cursorctl::CursorData {
            items: [
                "Bibata-Modern-Classic",
                "Capitaine Cursors",
                "Hu Tao",
                "Phinger",
            ]
            .iter()
            .map(|name| crate::cursorctl::CursorItem {
                theme: services::cursors::CursorTheme {
                    name: name.to_string(),
                    path: String::new(),
                    revision: String::new(),
                    animated: *name == "Hu Tao",
                },
                picture: String::new(),
            })
            .collect(),
            current: "Capitaine Cursors".into(),
            size: 24,
            colors: true,
            animation: true,
            ..Default::default()
        }),
        ..PanelData::default()
    }
}

#[test]
#[ignore]
fn frame_cost() {
    let mut engine = crate::theme::text_engine();
    let data = panel_data();
    let mut total = std::time::Duration::ZERO;
    for panel in [
        "control",
        "calendar",
        "battery",
        "audio",
        "system",
        "power",
        "notifications",
    ] {
        for round in 0..3 {
            if let Some((spent, frames)) =
                Overlay::frame_cost(&mut engine, panel, &data, (1920.0, 1080.0))
            {
                if round > 0 {
                    total += spent;
                }
                println!("{panel} round {round}: {frames} frames in {spent:?}");
            }
        }
    }
    println!("total {total:?}");
}

#[test]
#[ignore]
fn dump() {
    let Some(dir) = target() else {
        return;
    };
    let mut preview_config = (*config::current()).clone();
    if let Ok(style) = std::env::var("CHUHSHELL_PREVIEW_STYLE") {
        preview_config.theme.style = Some(style);
    }
    crate::style::select(&preview_config);
    crate::theme::apply_config(&preview_config);
    if let Some(palette) = std::env::var("CHUHSHELL_PREVIEW_PALETTE")
        .ok()
        .and_then(|name| crate::theme::builtin(&name))
    {
        crate::theme::set_palette(palette);
    }
    let mut engine = crate::theme::text_engine();
    let scale = crate::theme::scale();
    let bar_style = crate::style::current().bar;
    let edge = std::env::var("CHUHSHELL_PREVIEW_BAR")
        .ok()
        .and_then(|name| crate::dock::Edge::parse(&name))
        .unwrap_or_default();
    crate::dock::set(edge);
    let ends = 2.0 * (bar_style.side * scale).round();
    let depth = crate::dock::thickness(edge);
    let (width, height) = if edge.vertical() {
        (depth, (1080.0 - ends) as u32)
    } else {
        ((1920.0 - ends) as u32, depth)
    };
    let mut bar = Bar::new(&mut engine, width, height, &bar_model(), 0.0);
    let mut now = 0.0;
    while now < 2000.0 {
        bar.tick(now);
        now += 16.0;
    }
    if let Some(mut canvas) = Canvas::new(width, height) {
        bar.parts().0.collect_damage();
        canvas.render(
            bar.parts().0,
            &mut engine,
            &Damage::full(width as i32, height as i32),
        );
        save(&dir, "bar", canvas.data(), width, height);
    }
    let idle_model = BarModel {
        media: None,
        ..bar_model()
    };
    let mut bar = Bar::new(&mut engine, width, height, &idle_model, 0.0);
    let mut now = 0.0;
    while now < 2000.0 {
        bar.tick(now);
        now += 16.0;
    }
    if let Some(mut canvas) = Canvas::new(width, height) {
        bar.parts().0.collect_damage();
        canvas.render(
            bar.parts().0,
            &mut engine,
            &Damage::full(width as i32, height as i32),
        );
        save(&dir, "bar-idle", canvas.data(), width, height);
    }
    let panels = std::env::var("CHUHSHELL_PREVIEW_PANELS").unwrap_or_else(|_| {
        "control,calendar,battery,audio,system,power,notifications,music".into()
    });
    let until = std::env::var("CHUHSHELL_PREVIEW_UNTIL")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000.0);
    let data = panel_data();
    for panel in panels.split(',') {
        let mut overlay = Overlay::new();
        if let Some((pixels, w, h)) =
            overlay.preview(&mut engine, panel, &data, (1920.0, 1080.0), until)
        {
            save(&dir, panel, &pixels, w, h);
        }
    }
}
