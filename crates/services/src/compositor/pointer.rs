use std::{
    collections::VecDeque,
    io,
    sync::{Arc, Condvar, Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};

use serde::Deserialize;

use super::hyprland::{json, request};

type Point = (f64, f64);

const WINDOW: f64 = 50.0;
const PAUSE: f64 = 80.0;
const WARP: f64 = 500.0;
const START_SPEED: f64 = 350.0;
const STOP_SPEED: f64 = 220.0;
const SPACING: f64 = 20.0;
const SPACING_MS: f64 = 13.0;
const BURST: Duration = Duration::from_millis(400);
const RETRY: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Steps {
    pub output: String,
    pub points: Vec<(i32, i32)>,
}

#[derive(Deserialize)]
struct Screen {
    name: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    scale: f64,
    #[serde(default)]
    transform: u32,
}

#[derive(Default, Deserialize)]
struct Focus {
    #[serde(default)]
    fullscreen: i32,
}

#[derive(Default)]
struct Tracker {
    samples: VecDeque<(f64, Point)>,
    travelled: f64,
    trailing: bool,
}

fn distance(a: Point, b: Point) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

impl Tracker {
    fn feed(&mut self, now: f64, at: Point) -> Vec<Point> {
        let Some(&(before, from)) = self.samples.back() else {
            self.samples.push_back((now, at));
            return Vec::new();
        };
        let step = distance(from, at);
        if now - before > PAUSE || step > WARP {
            self.samples.clear();
            self.travelled = 0.0;
            self.trailing = false;
        }
        while self
            .samples
            .front()
            .is_some_and(|(time, _)| now - time > WINDOW)
        {
            self.samples.pop_front();
        }
        self.samples.push_back((now, at));
        let Some(&(first, start)) = self.samples.front() else {
            return Vec::new();
        };
        if first >= now {
            return Vec::new();
        }
        let speed = distance(start, at) / (now - first) * 1000.0;
        let limit = if self.trailing {
            STOP_SPEED
        } else {
            START_SPEED
        };
        self.trailing = speed >= limit;
        if !self.trailing {
            self.travelled = 0.0;
            return Vec::new();
        }
        let spacing = SPACING.max(speed * SPACING_MS / 1000.0);
        let mut points = Vec::new();
        let mut along = spacing - self.travelled;
        while along <= step {
            let part = along.max(0.0) / step;
            points.push((
                from.0 + (at.0 - from.0) * part,
                from.1 + (at.1 - from.1) * part,
            ));
            along += spacing;
        }
        self.travelled = step - (along - spacing);
        points
    }
}

fn parse_position(reply: &str) -> Option<Point> {
    let (x, y) = reply.trim().split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

fn position() -> io::Result<Point> {
    let reply = request("cursorpos")?;
    parse_position(&reply)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "unexpected cursor position"))
}

fn locate(screens: &[Screen], points: &[Point]) -> Option<Steps> {
    let last = points.last()?;
    let screen = screens.iter().find(|screen| {
        let (width, height) = if screen.transform % 2 == 1 {
            (screen.height, screen.width)
        } else {
            (screen.width, screen.height)
        };
        let scale = if screen.scale > 0.0 {
            screen.scale
        } else {
            1.0
        };
        let (x, y) = (last.0 - screen.x, last.1 - screen.y);
        x >= 0.0 && y >= 0.0 && x < width / scale && y < height / scale
    })?;
    Some(Steps {
        output: screen.name.clone(),
        points: points
            .iter()
            .map(|(x, y)| ((x - screen.x).round() as i32, (y - screen.y).round() as i32))
            .collect(),
    })
}

fn screens() -> io::Result<Vec<Screen>> {
    let focus: Focus = json("j/activewindow")?;
    if focus.fullscreen > 1 {
        return Ok(Vec::new());
    }
    json("j/monitors")
}

fn pace(still: Duration) -> Duration {
    Duration::from_millis(match still.as_millis() {
        0..400 => 16,
        400..5000 => 40,
        _ => 100,
    })
}

struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    fn set(&self, open: bool) {
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = open;
        self.changed.notify_all();
    }

    fn wait(&self) -> bool {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = !*open;
        while !*open {
            open = self
                .changed
                .wait(open)
                .unwrap_or_else(PoisonError::into_inner);
        }
        waited
    }
}

fn follow(gate: &Gate, callback: impl Fn(Steps)) {
    let start = Instant::now();
    let mut tracker = Tracker::default();
    let mut last = None;
    let mut moved = Instant::now();
    let mut burst: Option<Instant> = None;
    let mut visible = Vec::new();
    let mut failed = false;
    loop {
        if gate.wait() {
            tracker = Tracker::default();
            burst = None;
        }
        let at = match position() {
            Ok(at) => at,
            Err(err) => {
                if !failed {
                    log::warn!("cursor position: {err}");
                }
                failed = true;
                thread::sleep(RETRY);
                continue;
            }
        };
        failed = false;
        if last.replace(at) != Some(at) {
            moved = Instant::now();
        }
        let points = tracker.feed(start.elapsed().as_secs_f64() * 1000.0, at);
        if !points.is_empty() {
            if burst.is_none_or(|seen| seen.elapsed() > BURST) {
                visible = screens().unwrap_or_default();
            }
            burst = Some(Instant::now());
            if let Some(steps) = locate(&visible, &points) {
                callback(steps);
            }
        }
        thread::sleep(pace(moved.elapsed()));
    }
}

pub struct Follower {
    gate: Arc<Gate>,
}

impl Follower {
    pub fn spawn(callback: impl Fn(Steps) + Send + 'static) -> io::Result<Self> {
        let gate = Arc::new(Gate {
            open: Mutex::new(false),
            changed: Condvar::new(),
        });
        let shared = gate.clone();
        thread::Builder::new()
            .name("pointer".into())
            .spawn(move || follow(&shared, callback))?;
        Ok(Self { gate })
    }

    pub fn set_active(&self, active: bool) {
        self.gate.set(active);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(tracker: &mut Tracker, step: f64, count: usize) -> Vec<Point> {
        (0..count)
            .flat_map(|index| tracker.feed(index as f64 * 16.0, (index as f64 * step, 100.0)))
            .collect()
    }

    #[test]
    fn very_slow_movement_leaves_no_steps() {
        assert!(run(&mut Tracker::default(), 4.0, 60).is_empty());
    }

    #[test]
    fn calm_movement_leaves_steps() {
        let points = run(&mut Tracker::default(), 7.0, 60);
        assert!((18..=21).contains(&points.len()), "{}", points.len());
    }

    #[test]
    fn a_started_trail_survives_slowing_down() {
        let mut tracker = Tracker::default();
        run(&mut tracker, 7.0, 20);
        let slower = |index: usize| {
            let at = (133.0 + index as f64 * 4.0, 100.0);
            (304.0 + index as f64 * 16.0, at)
        };
        let count = (1..40)
            .map(slower)
            .map(|(now, at)| tracker.feed(now, at).len())
            .sum::<usize>();
        assert!(count >= 6, "{count}");
    }

    #[test]
    fn fast_movement_leaves_even_steps() {
        let points = run(&mut Tracker::default(), 48.0, 10);
        assert!((8..=14).contains(&points.len()), "{points:?}");
        for pair in points.windows(2) {
            let gap = pair[1].0 - pair[0].0;
            assert!((gap - 39.0).abs() < 1.0, "{gap}");
        }
    }

    #[test]
    fn warps_and_pauses_leave_no_steps() {
        let mut tracker = Tracker::default();
        assert!(tracker.feed(0.0, (0.0, 0.0)).is_empty());
        assert!(tracker.feed(16.0, (1200.0, 0.0)).is_empty());
        assert!(tracker.feed(400.0, (1500.0, 0.0)).is_empty());
    }

    #[test]
    fn positions_parse() {
        assert_eq!(parse_position("1333, 253"), Some((1333.0, 253.0)));
        assert_eq!(parse_position("-5, 7\n"), Some((-5.0, 7.0)));
        assert_eq!(parse_position("unknown request"), None);
    }

    #[test]
    fn steps_are_local_to_their_screen() {
        let screen = |name: &str, x, transform| Screen {
            name: name.into(),
            x,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
            scale: 1.0,
            transform,
        };
        let screens = [screen("A", 0.0, 0), screen("B", 1920.0, 1)];
        assert_eq!(
            locate(&screens, &[(1900.0, 5.0), (2000.0, 1500.0)]),
            Some(Steps {
                output: "B".into(),
                points: vec![(-20, 5), (80, 1500)],
            })
        );
        assert_eq!(locate(&screens, &[(3100.0, 5.0)]), None);
        assert_eq!(locate(&[], &[(10.0, 5.0)]), None);
    }
}
