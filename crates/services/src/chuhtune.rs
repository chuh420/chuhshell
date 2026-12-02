use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

pub const PLAYER: &str = "org.mpris.MediaPlayer2.chuhtune";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub running: bool,
    pub has_track: bool,
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub liked: bool,
    pub shuffle: bool,
    pub repeat: String,
    pub volume: f64,
    pub cover: Option<PathBuf>,
    pub line: Option<String>,
    pub window: bool,
}

pub fn socket() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("chuhtune.sock")
}

pub fn request(args: &[&str]) -> Option<String> {
    let mut stream = UnixStream::connect(socket()).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_millis(800)))
        .ok()?;
    stream
        .set_write_timeout(Some(Duration::from_millis(800)))
        .ok()?;
    let mut line = serde_json::to_string(args).ok()?;
    line.push('\n');
    stream.write_all(line.as_bytes()).ok()?;
    let mut reply = String::new();
    stream.read_to_string(&mut reply).ok()?;
    let body = reply.trim_end().strip_prefix("ok")?;
    Some(body.trim_start().to_string())
}

pub fn send(args: &[&str]) -> bool {
    request(args).is_some()
}

pub fn parse(status: &str, lyrics: Option<&str>) -> Option<Status> {
    let value: serde_json::Value = serde_json::from_str(status).ok()?;
    let mut out = Status {
        running: true,
        playing: value.get("playing")?.as_bool()?,
        position: value
            .get("position")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0),
        shuffle: value
            .get("shuffle")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        repeat: value
            .get("repeat")
            .and_then(|v| v.as_str())
            .unwrap_or("off")
            .to_string(),
        volume: value.get("volume").and_then(|v| v.as_f64()).unwrap_or(1.0),
        window: value
            .get("window")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        ..Status::default()
    };
    if let Some(track) = value.get("track").filter(|track| track.is_object()) {
        let text = |key: &str| {
            track
                .get(key)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        out.has_track = true;
        out.title = text("title");
        out.artist = text("artist");
        out.album = text("album");
        out.duration = track
            .get("duration")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        out.liked = track
            .get("liked")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        out.cover = track
            .get("cover")
            .and_then(|v| v.as_str())
            .map(PathBuf::from);
    }
    if let Some(lyrics) = lyrics
        && let Ok(value) = serde_json::from_str::<serde_json::Value>(lyrics)
    {
        out.line = value
            .get("line")
            .and_then(|v| v.as_str())
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string);
    }
    Some(out)
}

pub fn status() -> Status {
    let Some(text) = request(&["status"]) else {
        return Status::default();
    };
    let lyrics = request(&["lyrics"]);
    parse(&text, lyrics.as_deref()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_status_with_track() {
        let text = r#"{"muted":false,"playing":true,"position":12.5,"repeat":"all","shuffle":true,"track":{"album":"Discovery","artist":"Daft Punk","cover":"/c/x.png","duration":320.0,"id":3,"liked":true,"path":"/m/a.opus","title":"One More Time"},"volume":0.8,"window":false}"#;
        let status = parse(text, Some(r#"{"line":"one more time","synced":true}"#)).unwrap();
        assert!(status.running && status.has_track && status.playing && status.liked);
        assert_eq!(status.title, "One More Time");
        assert_eq!(status.duration, 320.0);
        assert_eq!(status.repeat, "all");
        assert_eq!(status.cover, Some(PathBuf::from("/c/x.png")));
        assert_eq!(status.line.as_deref(), Some("one more time"));
    }

    #[test]
    fn parses_idle_status() {
        let text = r#"{"playing":false,"position":0.0,"track":null,"volume":1.0}"#;
        let status = parse(text, Some(r#"{"line":null}"#)).unwrap();
        assert!(status.running && !status.has_track && status.line.is_none());
        assert_eq!(parse("nope", None), None);
        assert_eq!(parse("{}", None), None);
    }
}
