use platform::MouseButton;
use ui::{
    Node, NodeId, Paint, TextEngine, TextSpec, Tree, Weight,
    anim::Millis,
    input::{AreaId, Input, InputEvent},
    layout::center,
    widgets::{Chip, Label, Slider, SliderStyle},
};

use super::{
    PanelAction, PanelData, TooltipSpot,
    kit::{chip, label, rect},
};
use crate::musicctl::{COVER, MusicCommand};
use crate::theme;

pub struct MusicPanel {
    pub root: NodeId,
    title: Label,
    art_box: NodeId,
    art: NodeId,
    glyph: Label,
    song: Label,
    artist: Label,
    album: Label,
    lyric_card: NodeId,
    lyric: Label,
    slider: Slider,
    elapsed: Label,
    total: Label,
    shuffle: Chip,
    previous: Chip,
    toggle: Chip,
    next: Chip,
    repeat: Chip,
    like: Chip,
    open: Chip,
    shown_art: super::Art,
    data: services::chuhtune::Status,
    width: f32,
}

fn time(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

fn wrap(text: &str, size: f32, color: ui::Color, weight: Weight, lines: usize) -> TextSpec {
    let mut spec = TextSpec::plain(text, crate::theme::font(), size, color);
    if let Some(span) = spec.spans.first_mut() {
        span.weight = weight;
    }
    spec.max_lines = Some(lines);
    spec
}

impl MusicPanel {
    pub fn new(
        tree: &mut Tree,
        input: &mut Input,
        engine: &mut TextEngine,
        parent: NodeId,
        data: &PanelData,
        now: Millis,
    ) -> Self {
        let root = tree.add(parent, Node::new(0.0, 0.0, 0.0, 0.0));
        let title = super::kit::title(tree, engine, root, "󰝚", "music", crate::decor::SOUND);
        let art_box = tree.add(
            root,
            Node::rect(
                0.0,
                0.0,
                COVER,
                COVER,
                ui::RectPaint::solid(theme::surface(), 14.0),
            ),
        );
        let glyph = Label::new(
            tree,
            engine,
            art_box,
            TextSpec::plain("󰝚", crate::theme::icons(), 46.0, theme::line()),
        );
        let art = tree.add(art_box, Node::new(0.0, 0.0, COVER, COVER));
        let song = Label::new(
            tree,
            engine,
            root,
            wrap("", 17.0, theme::text(), Weight::Medium, 2),
        );
        let artist = label(tree, engine, root, "", 12.5, theme::text());
        let album = label(tree, engine, root, "", 11.0, theme::muted());
        let lyric_card = rect(tree, root, theme::surface(), 12.0);
        let lyric = Label::new(
            tree,
            engine,
            lyric_card,
            wrap("", 12.5, theme::text(), Weight::Medium, 2),
        );
        let style = SliderStyle {
            track: theme::elevated(),
            handle: theme::text(),
        };
        let slider = Slider::new(tree, input, root, &style, theme::green(), 0.0, 1.0);
        let elapsed = label(tree, engine, root, "0:00", 10.5, theme::muted());
        let total = label(tree, engine, root, "0:00", 10.5, theme::muted());
        let small = |tree: &mut Tree, input: &mut Input, engine: &mut TextEngine, glyph: &str| {
            chip(
                tree,
                input,
                engine,
                root,
                glyph,
                theme::text(),
                true,
                Some(21.0),
            )
        };
        let shuffle = small(tree, input, engine, "󰒝");
        let previous = small(tree, input, engine, "󰒮");
        let mut toggle = chip(
            tree,
            input,
            engine,
            root,
            "󰐊",
            theme::dim(),
            true,
            Some(27.0),
        );
        toggle.color_override = Some(theme::green());
        toggle.jump_color(input);
        let next = small(tree, input, engine, "󰒭");
        let repeat = small(tree, input, engine, "󰑖");
        let like = small(tree, input, engine, "󰋕");
        let open = chip(
            tree,
            input,
            engine,
            root,
            "open chuhtune",
            theme::text(),
            false,
            None,
        );
        let mut panel = Self {
            root,
            title,
            art_box,
            art,
            glyph,
            song,
            artist,
            album,
            lyric_card,
            lyric,
            slider,
            elapsed,
            total,
            shuffle,
            previous,
            toggle,
            next,
            repeat,
            like,
            open,
            shown_art: super::Art(None),
            data: services::chuhtune::Status::default(),
            width: 0.0,
        };
        panel.sync(tree, engine, data, now);
        panel
    }

    pub fn areas(&self) -> Vec<AreaId> {
        vec![
            self.slider.area,
            self.shuffle.area,
            self.previous.area,
            self.toggle.area,
            self.next.area,
            self.repeat.area,
            self.like.area,
            self.open.area,
        ]
    }

    pub fn sync(
        &mut self,
        tree: &mut Tree,
        engine: &mut TextEngine,
        data: &PanelData,
        now: Millis,
    ) {
        let status = &data.music;
        self.data = status.clone();
        let (song, artist) = if !status.running {
            (
                "chuhtune is not running".to_string(),
                "start it to play your music".to_string(),
            )
        } else if !status.has_track {
            (
                "nothing playing".to_string(),
                "press play to start your library".to_string(),
            )
        } else {
            (status.title.clone(), status.artist.clone())
        };
        self.song
            .set_spec(engine, wrap(&song, 17.0, theme::text(), Weight::Medium, 2));
        self.artist.set_text(engine, &artist);
        self.album.set_text(engine, &status.album);
        let line = status.line.clone().unwrap_or_default();
        self.lyric
            .set_spec(engine, wrap(&line, 12.5, theme::text(), Weight::Medium, 2));
        self.elapsed.set_text(engine, &time(status.position));
        self.total.set_text(engine, &time(status.duration));
        self.slider.to = status.duration.max(1.0);
        self.slider.set_value(status.position);
        self.toggle
            .set_label(engine, if status.playing { "󰏤" } else { "󰐊" }, 27.0);
        self.repeat.set_label(
            engine,
            if status.repeat == "one" {
                "󰑘"
            } else {
                "󰑖"
            },
            21.0,
        );
        self.like
            .set_label(engine, if status.liked { "󰋑" } else { "󰋕" }, 21.0);
        self.shuffle.set_label(engine, "󰒝", 21.0);
        self.previous.set_label(engine, "󰒮", 21.0);
        self.next.set_label(engine, "󰒭", 21.0);
        self.open.set_label(
            engine,
            if status.running {
                "open chuhtune"
            } else {
                "start chuhtune"
            },
            12.0,
        );
        let accent = |on: bool| if on { theme::green() } else { theme::muted() };
        self.shuffle.set_ink(now, accent(status.shuffle));
        self.repeat.set_ink(now, accent(status.repeat != "off"));
        self.like.set_ink(now, accent(status.liked));
        let enabled = |on: bool| if on { theme::text() } else { theme::line() };
        self.previous.set_ink(now, enabled(status.has_track));
        self.next.set_ink(now, enabled(status.has_track));
        if self.shown_art != data.music_art {
            self.shown_art = data.music_art.clone();
            if let Some(node) = tree.get_mut(self.art) {
                node.paint = match &self.shown_art.0 {
                    Some(pixmap) => Paint::Image(pixmap.clone()),
                    None => Paint::None,
                };
            }
            tree.set_visible(self.glyph.node, self.shown_art.0.is_none());
        }
        if self.width > 0.0 {
            let width = self.width;
            self.layout(tree, engine, width, 0.0);
        }
    }

    pub fn layout(&mut self, tree: &mut Tree, engine: &mut TextEngine, width: f32, _height: f32) {
        self.width = width;
        let h = |label: &Label| label.implicit_height().ceil();
        let title_h = h(&self.title);
        self.title.place(tree, 0.0, 0.0, width, title_h);
        let top = title_h + 16.0;
        tree.set_pos(self.art_box, 0.0, top);
        tree.set_size(self.art_box, COVER, COVER);
        let (gw, gh) = (
            self.glyph.implicit_width().ceil(),
            self.glyph.implicit_height().ceil(),
        );
        self.glyph
            .place(tree, center(COVER, gw), center(COVER, gh), gw, gh);
        let tx = COVER + 18.0;
        let tw = (width - tx).max(40.0);
        let song_h = self.song.wrap(engine, tw, 2).ceil();
        let artist_h = h(&self.artist);
        let album_h = if self.data.album.is_empty() {
            0.0
        } else {
            h(&self.album)
        };
        let like_size = 32.0;
        let block = song_h + 6.0 + artist_h + 3.0 + album_h + 12.0 + like_size;
        let ty = top + ((COVER - block) / 2.0).max(0.0);
        self.song.place(tree, tx, ty, tw, song_h);
        self.artist.place(
            tree,
            tx,
            ty + song_h + 6.0,
            tw.min(self.artist.implicit_width().ceil()),
            artist_h,
        );
        self.album.place(
            tree,
            tx,
            ty + song_h + 6.0 + artist_h + 3.0,
            tw.min(self.album.implicit_width().ceil()),
            album_h,
        );
        tree.set_visible(self.album.node, album_h > 0.0);
        let like_y = ty + block - like_size;
        self.like
            .place_sized(tree, tx - 6.0, like_y, like_size, like_size);
        tree.set_visible(self.like.root, self.data.has_track);
        let mut y = top + COVER + 16.0;
        let has_line = self.data.line.is_some();
        tree.set_visible(self.lyric_card, has_line);
        if has_line {
            let lyric_h = self.lyric.wrap(engine, width - 28.0, 2).ceil();
            let card_h = lyric_h + 20.0;
            tree.set_pos(self.lyric_card, 0.0, y);
            tree.set_size(self.lyric_card, width, card_h);
            self.lyric.place(tree, 14.0, 10.0, width - 28.0, lyric_h);
            y += card_h + 12.0;
        }
        let time_w = 38.0;
        let elapsed_h = h(&self.elapsed);
        self.elapsed
            .place(tree, 0.0, y + center(24.0, elapsed_h), time_w, elapsed_h);
        let total_w = self.total.implicit_width().ceil();
        self.total.place(
            tree,
            width - total_w,
            y + center(24.0, elapsed_h),
            total_w,
            elapsed_h,
        );
        self.slider
            .place(tree, time_w, y, width - time_w * 2.0, 24.0);
        y += 24.0 + 12.0;
        let small = 36.0;
        let big = 48.0;
        let gap = 14.0;
        let row = small * 4.0 + big + gap * 4.0;
        let mut x = center(width, row);
        for chip in [&mut self.shuffle, &mut self.previous] {
            chip.place_sized(tree, x, y + center(big, small), small, small);
            x += small + gap;
        }
        self.toggle.place_sized(tree, x, y, big, big);
        x += big + gap;
        for chip in [&mut self.next, &mut self.repeat] {
            chip.place_sized(tree, x, y + center(big, small), small, small);
            x += small + gap;
        }
        y += big + 16.0;
        let open_w = self.open.implicit_width().ceil() + 24.0;
        let open_h = self.open.implicit_height().ceil();
        self.open
            .place_sized(tree, center(width, open_w), y, open_w, open_h);
        let active = self.data.running;
        for chip in [
            &self.shuffle,
            &self.previous,
            &self.toggle,
            &self.next,
            &self.repeat,
        ] {
            tree.set_visible(chip.root, active);
        }
        tree.set_visible(self.slider.root, active && self.data.has_track);
        tree.set_visible(self.elapsed.node, active && self.data.has_track);
        tree.set_visible(self.total.node, active && self.data.has_track);
    }

    pub fn tick(&mut self, tree: &mut Tree, input: &Input, now: Millis) -> bool {
        let mut running = false;
        self.toggle.color_override = Some(if self.toggle.hovered(input) {
            theme::lift(theme::green(), 0.15)
        } else {
            theme::green()
        });
        for chip in [
            &mut self.shuffle,
            &mut self.previous,
            &mut self.toggle,
            &mut self.next,
            &mut self.repeat,
            &mut self.like,
            &mut self.open,
        ] {
            chip.sync(now, input);
            running |= chip.tick(tree, now);
        }
        tree.set_radius(self.toggle.root, 24.0);
        running |= self.slider.tick(tree, input, now);
        for label in [
            &self.title,
            &self.glyph,
            &self.song,
            &self.artist,
            &self.album,
            &self.lyric,
            &self.elapsed,
            &self.total,
        ] {
            label.sync(tree);
        }
        running
    }

    pub fn handle(
        &mut self,
        tree: &Tree,
        events: &[InputEvent],
        pointer: (f32, f32),
    ) -> Vec<PanelAction> {
        let mut actions = Vec::new();
        for event in events {
            match *event {
                InputEvent::Press(area, MouseButton::Left) if area == self.slider.area => {
                    self.slider.press(tree, pointer.0, pointer.1);
                }
                InputEvent::Release(area, MouseButton::Left) if area == self.slider.area => {
                    if let Some(value) = self.slider.release(tree, pointer.0, pointer.1) {
                        actions.push(PanelAction::Music(MusicCommand::Seek(value.round() as i64)));
                    }
                }
                InputEvent::Click(area, MouseButton::Left) => {
                    let command = if area == self.toggle.area {
                        Some(MusicCommand::Toggle)
                    } else if area == self.previous.area {
                        Some(MusicCommand::Previous)
                    } else if area == self.next.area {
                        Some(MusicCommand::Next)
                    } else if area == self.shuffle.area {
                        Some(MusicCommand::Shuffle)
                    } else if area == self.repeat.area {
                        Some(MusicCommand::Repeat)
                    } else if area == self.like.area {
                        Some(MusicCommand::Like)
                    } else if area == self.open.area {
                        Some(MusicCommand::Open)
                    } else {
                        None
                    };
                    if let Some(command) = command {
                        actions.push(PanelAction::Music(command));
                    }
                }
                _ => {}
            }
        }
        actions
    }

    pub fn motion(&mut self, tree: &Tree, input: &Input, x: f32, y: f32) {
        if input.pressed(self.slider.area) {
            let _ = self.slider.motion(tree, x, y);
        }
    }

    pub fn key(&mut self, event: &platform::KeyEvent) -> (bool, Vec<PanelAction>) {
        if !event.pressed {
            return (false, Vec::new());
        }
        let command = match event.utf8.as_deref() {
            Some(" ") | Some("k") => Some(MusicCommand::Toggle),
            Some("n") => Some(MusicCommand::Next),
            Some("p") => Some(MusicCommand::Previous),
            Some("l") => Some(MusicCommand::Like),
            Some("s") => Some(MusicCommand::Shuffle),
            Some("r") => Some(MusicCommand::Repeat),
            Some("o") => Some(MusicCommand::Open),
            _ => None,
        };
        match command {
            Some(command) => (true, vec![PanelAction::Music(command)]),
            None => (false, Vec::new()),
        }
    }

    pub fn tooltip(&self, input: &Input) -> Option<TooltipSpot> {
        let tips = [
            (&self.shuffle, "shuffle  ·  s"),
            (&self.previous, "previous  ·  p"),
            (&self.toggle, "play or pause  ·  space"),
            (&self.next, "next  ·  n"),
            (&self.repeat, "repeat  ·  r"),
            (&self.like, "like  ·  l"),
        ];
        for (chip, text) in tips {
            if chip.hovered(input) {
                return Some(TooltipSpot {
                    key: chip.area,
                    text: text.to_string(),
                    node: chip.root,
                    width: chip.width(),
                    height: chip.height(),
                });
            }
        }
        None
    }
}
