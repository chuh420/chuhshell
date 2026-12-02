use std::{path::PathBuf, sync::Arc, time::Duration};

use services::chuhtune::{self, Status};
use ui::tiny_skia::Pixmap;

use crate::{
    app::{App, ServiceEvent},
    icons,
};

pub const COVER: f32 = 152.0;
const POLL: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicCommand {
    Toggle,
    Next,
    Previous,
    Shuffle,
    Repeat,
    Like,
    Open,
    Seek(i64),
}

#[derive(Default)]
pub struct Music {
    pub status: Status,
    pub art: Option<Arc<Pixmap>>,
    art_key: Option<PathBuf>,
    polling: bool,
    busy: bool,
}

impl App {
    pub fn music_panel_changed(&mut self, panel: &str) {
        if panel != "music" || self.music.polling {
            return;
        }
        self.music.polling = true;
        self.music_poll();
        self.add_timer(POLL, |app| {
            if app.state.panel == "music" {
                app.music_poll();
                Some(POLL)
            } else {
                app.music.polling = false;
                None
            }
        });
    }

    fn music_poll(&mut self) {
        if self.music.busy {
            return;
        }
        self.music.busy = true;
        let sender = self.events.clone();
        std::thread::spawn(move || {
            let _ = sender.send(ServiceEvent::Music(chuhtune::status()));
        });
    }

    pub fn music_changed(&mut self, status: Status) {
        self.music.busy = false;
        if status.cover != self.music.art_key {
            self.music.art_key = status.cover.clone();
            self.music.art = None;
            if let Some(path) = status.cover.clone() {
                let sender = self.events.clone();
                let size = (COVER * crate::theme::scale()).round() as u32;
                let radius = ui::corner(14.0) * crate::theme::scale();
                std::thread::spawn(move || {
                    let art = icons::load_cover(&path, size, size)
                        .and_then(|cover| icons::rounded(&cover, radius));
                    let _ = sender.send(ServiceEvent::MusicArt(path, art));
                });
            }
        }
        if status != self.music.status {
            self.music.status = status;
            self.sync();
        }
    }

    pub fn music_art_loaded(&mut self, key: PathBuf, art: Option<Pixmap>) {
        if Some(&key) == self.music.art_key.as_ref() {
            self.music.art = art.map(Arc::new);
            self.sync();
        }
    }

    pub fn music_command(&mut self, command: MusicCommand) {
        if command == MusicCommand::Open {
            self.state.panel.clear();
            self.sync();
            if self.music.status.running {
                std::thread::spawn(|| chuhtune::send(&["show"]));
            } else {
                let plan = services::apps::LaunchPlan {
                    argv: vec!["chuhtune".into()],
                    cwd: None,
                    env: Vec::new(),
                };
                match services::apps::scope_command(&plan).spawn() {
                    Ok(mut child) => {
                        std::thread::spawn(move || {
                            let _ = child.wait();
                        });
                    }
                    Err(err) => log::warn!("chuhtune: {err}"),
                }
            }
            return;
        }
        let args: Vec<String> = match command {
            MusicCommand::Toggle => vec!["toggle".into()],
            MusicCommand::Next => vec!["next".into()],
            MusicCommand::Previous => vec!["previous".into()],
            MusicCommand::Shuffle => vec!["shuffle".into()],
            MusicCommand::Repeat => vec!["repeat".into()],
            MusicCommand::Like => vec!["like".into()],
            MusicCommand::Seek(at) => vec!["seek".into(), at.max(0).to_string()],
            MusicCommand::Open => Vec::new(),
        };
        let sender = self.events.clone();
        self.music.busy = true;
        std::thread::spawn(move || {
            let refs: Vec<&str> = args.iter().map(String::as_str).collect();
            chuhtune::send(&refs);
            let _ = sender.send(ServiceEvent::Music(chuhtune::status()));
        });
    }

    pub fn music_is_chuhtune(&self) -> bool {
        self.media
            .track
            .as_ref()
            .is_some_and(|track| track.player == chuhtune::PLAYER)
    }
}
