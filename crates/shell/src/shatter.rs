use platform::{
    CaptureId, Damage, Edges, InputRegion, KeyboardMode, Layer, LayerConfig, OutputId, Platform,
    Rect, SurfaceId,
};
use services::compositor::Placement;
use ui::{Glitch, anim::Millis};

use crate::dock::Edge;

const DURATION: Millis = 300.0;
const HOLD: Millis = 40.0;
const PATIENCE: Millis = 150.0;

const SMALLEST: i32 = 48;
const MOST: usize = 6;

fn layer_config(output: OutputId, area: Option<Rect>) -> LayerConfig {
    LayerConfig {
        namespace: "material-shatter".into(),
        layer: Layer::Top,
        anchor: Edges {
            top: true,
            bottom: area.is_none(),
            left: true,
            right: area.is_none(),
        },
        margin_top: area.map_or(0, |area| area.y),
        margin_right: 0,
        margin_bottom: 0,
        margin_left: area.map_or(0, |area| area.x),
        width: area.map_or(0, |area| area.width as u32),
        height: area.map_or(0, |area| area.height as u32),
        exclusive_zone: if area.is_some() { -1 } else { 0 },
        keyboard: KeyboardMode::None,
        input: InputRegion::Empty,
        output: Some(output),
    }
}

struct Shard {
    surface: SurfaceId,
    capture: Option<CaptureId>,
    whole: bool,
    size: Option<(u32, u32)>,
    frame: Option<(u32, u32, Vec<u8>)>,
    image: Vec<u8>,
    post: Vec<u8>,
    requested: Millis,
    start: Option<Millis>,
    last: Option<Glitch>,
    seed: u64,
}

#[derive(Default)]
pub struct Shatter {
    shards: Vec<Shard>,
    workspace: Option<i32>,
}

pub fn window_area(place: &Placement, border: i32, output: (i32, i32)) -> Option<Rect> {
    let left = (place.x - border).max(0);
    let top = (place.y - border).max(0);
    let right = (place.x + place.width + border).min(output.0);
    let bottom = (place.y + place.height + border).min(output.1);
    let area = Rect::new(left, top, right - left, bottom - top);
    (area.width >= SMALLEST && area.height >= SMALLEST).then_some(area)
}

pub fn crop(
    frame: &[u8],
    width: u32,
    height: u32,
    size: (u32, u32),
    edge: Edge,
) -> Option<Vec<u8>> {
    let (w, h) = size;
    if w == 0 || h == 0 || width < w || height < h {
        return None;
    }
    let skip = if edge == Edge::Bottom {
        0
    } else {
        (height - h) as usize
    };
    let shift = if edge == Edge::Left {
        (width - w) as usize * 4
    } else {
        0
    };
    let row = width as usize * 4;
    let keep = w as usize * 4;
    let mut out = Vec::with_capacity(keep * h as usize);
    for y in 0..h as usize {
        let at = (skip + y) * row + shift;
        out.extend_from_slice(frame.get(at..at + keep)?);
    }
    Some(out)
}

pub fn fit(frame: &[u8], width: u32, height: u32, size: (u32, u32)) -> Option<Vec<u8>> {
    let (w, h) = (size.0 as usize, size.1 as usize);
    let (width, height) = (width as usize, height as usize);
    if w == 0 || h == 0 || width == 0 || height == 0 || frame.len() < width * height * 4 {
        return None;
    }
    if (w, h) == (width, height) {
        return Some(frame.to_vec());
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let row = y * height / h * width;
        for x in 0..w {
            let at = (row + x * width / w) * 4;
            out.extend_from_slice(&frame[at..at + 4]);
        }
    }
    Some(out)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn glitch(elapsed: Millis, seed: u64) -> Option<Glitch> {
    if elapsed >= DURATION {
        return None;
    }
    let p = (elapsed / DURATION) as f32;
    let frame = (elapsed / crate::cyber::FRAME_MS) as u64;
    let hot = ui::glitch::tint(crate::cyber::hot());
    let cold = ui::glitch::tint(crate::theme::blue());
    Some(Glitch {
        seed: seed ^ frame.wrapping_mul(0x2545_f491_4f6c_dd1d),
        amount: (0.35 + 0.65 * p).min(1.0),
        split: (2.0 + 8.0 * p).round(),
        opacity: 1.0,
        scan: true,
        tint_a: hot,
        tint_b: cold,
        collapse: 0.0,
        erase: if elapsed < HOLD {
            0.0
        } else {
            smooth(((elapsed - HOLD) / (DURATION - HOLD)) as f32 * 1.1)
        },
        erase_seed: seed,
    })
}

impl Shard {
    fn begin(&mut self, platform: &mut Platform, now: Millis) -> bool {
        if self.start.is_some() {
            return true;
        }
        let Some(size) = self.size else {
            return true;
        };
        let Some((width, height, frame)) = self.frame.take() else {
            return true;
        };
        let image = if self.whole {
            crop(&frame, width, height, size, crate::dock::current())
        } else {
            fit(&frame, width, height, size)
        };
        let Some(image) = image else {
            return false;
        };
        self.image = image;
        self.start = Some(now);
        self.draw(platform, now)
    }

    fn draw(&mut self, platform: &mut Platform, now: Millis) -> bool {
        let (Some(start), Some((width, height))) = (self.start, self.size) else {
            return !self.stale(now);
        };
        let Some(fx) = glitch(now - start, self.seed) else {
            return false;
        };
        if self.last == Some(fx) {
            platform.schedule_frame(self.surface);
            return true;
        }
        ui::glitch::apply(
            &self.image,
            &mut self.post,
            width as usize,
            height as usize,
            &fx,
        );
        let full = Damage::full(width as i32, height as i32);
        platform.present(self.surface, &self.post, &full, true);
        self.last = Some(fx);
        true
    }

    fn stale(&self, now: Millis) -> bool {
        self.start.is_none() && now - self.requested > PATIENCE
    }
}

impl Shatter {
    pub fn owns(&self, surface: SurfaceId) -> bool {
        self.shards.iter().any(|shard| shard.surface == surface)
    }

    pub fn workspace_changed(
        &mut self,
        platform: &mut Platform,
        output: Option<OutputId>,
        workspace: i32,
        left_windows: bool,
        now: Millis,
    ) {
        let previous = self.workspace.replace(workspace);
        if previous.is_none_or(|id| id == workspace) {
            return;
        }
        self.retire(platform, |shard| !shard.whole || shard.stale(now));
        let Some(output) = output.filter(|_| left_windows) else {
            return;
        };
        if self.shards.is_empty() {
            self.shatter(platform, output, None, now);
        }
    }

    pub fn window_changed(
        &mut self,
        platform: &mut Platform,
        output: OutputId,
        area: Rect,
        now: Millis,
    ) {
        self.retire(platform, |shard| shard.stale(now));
        if self.shards.len() < MOST && !self.shards.iter().any(|shard| shard.whole) {
            self.shatter(platform, output, Some(area), now);
        }
    }

    fn shatter(
        &mut self,
        platform: &mut Platform,
        output: OutputId,
        area: Option<Rect>,
        now: Millis,
    ) {
        if !crate::cyber::active() || !platform.can_capture() {
            return;
        }
        let Some(capture) = platform.capture(output, area) else {
            return;
        };
        let place = area.map_or(0, |area| (area.x as u64) << 16 | area.y as u64);
        self.shards.push(Shard {
            surface: platform.create_layer_surface(&layer_config(output, area)),
            capture: Some(capture),
            whole: area.is_none(),
            size: None,
            frame: None,
            image: Vec::new(),
            post: Vec::new(),
            requested: now,
            start: None,
            last: None,
            seed: (now as u64).wrapping_mul(0x9e37_79b9) ^ place,
        });
    }

    fn retire(&mut self, platform: &mut Platform, done: impl Fn(&Shard) -> bool) {
        let before = self.shards.len();
        self.shards.retain(|shard| {
            let done = done(shard);
            if done {
                platform.destroy_surface(shard.surface);
            }
            !done
        });
        if self.shards.len() != before && self.shards.is_empty() {
            crate::memory::trim();
        }
    }

    fn update(
        &mut self,
        platform: &mut Platform,
        surface: SurfaceId,
        step: impl FnOnce(&mut Shard, &mut Platform) -> bool,
    ) {
        let Some(shard) = self
            .shards
            .iter_mut()
            .find(|shard| shard.surface == surface)
        else {
            return;
        };
        if !step(shard, platform) {
            self.retire(platform, |shard| shard.surface == surface);
        }
    }

    pub fn configure(
        &mut self,
        platform: &mut Platform,
        surface: SurfaceId,
        width: u32,
        height: u32,
        now: Millis,
    ) {
        self.update(platform, surface, |shard, platform| {
            shard.size = Some((width, height));
            shard.begin(platform, now)
        });
    }

    fn capturing(&self, id: CaptureId) -> Option<SurfaceId> {
        self.shards
            .iter()
            .find(|shard| shard.capture == Some(id))
            .map(|shard| shard.surface)
    }

    pub fn captured(&mut self, platform: &mut Platform, id: CaptureId, now: Millis) {
        let capture = platform.take_capture(id);
        let Some(surface) = self.capturing(id) else {
            return;
        };
        self.update(platform, surface, |shard, platform| {
            shard.capture = None;
            let Some(capture) = capture else {
                return false;
            };
            shard.frame = Some((capture.width, capture.height, capture.pixels));
            shard.begin(platform, now)
        });
    }

    pub fn failed(&mut self, platform: &mut Platform, id: CaptureId) -> bool {
        let Some(surface) = self.capturing(id) else {
            return false;
        };
        self.update(platform, surface, |_, _| false);
        true
    }

    pub fn draw(&mut self, platform: &mut Platform, surface: SurfaceId, now: Millis) {
        self.update(platform, surface, |shard, platform| {
            shard.draw(platform, now)
        });
    }

    pub fn closed(&mut self, surface: SurfaceId) {
        self.shards.retain(|shard| shard.surface != surface);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_drops_the_side_of_the_bar() {
        let frame: Vec<u8> = (0..3 * 2 * 4).map(|value| value as u8).collect();
        let out = |edge| crop(&frame, 2, 3, (1, 2), edge);
        assert_eq!(out(Edge::Top), Some(vec![8, 9, 10, 11, 16, 17, 18, 19]));
        assert_eq!(out(Edge::Bottom), Some(vec![0, 1, 2, 3, 8, 9, 10, 11]));
        assert_eq!(
            crop(&frame, 2, 3, (1, 3), Edge::Left),
            Some(vec![4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23])
        );
        assert_eq!(crop(&frame, 2, 3, (3, 1), Edge::Top), None);
        assert_eq!(crop(&frame, 2, 3, (0, 1), Edge::Top), None);
    }

    #[test]
    fn fit_samples_a_scaled_capture() {
        let frame: Vec<u8> = (0..4u8).flat_map(|value| [value; 4]).collect();
        assert_eq!(fit(&frame, 4, 1, (4, 1)), Some(frame.clone()));
        assert_eq!(
            fit(&frame, 4, 1, (2, 1)),
            Some(vec![0, 0, 0, 0, 2, 2, 2, 2])
        );
        assert_eq!(fit(&frame, 4, 1, (0, 1)), None);
        assert_eq!(fit(&frame, 4, 2, (4, 1)), None);
    }

    #[test]
    fn window_area_includes_the_border_and_stays_on_the_output() {
        let place = |x, y, width, height| Placement {
            x,
            y,
            width,
            height,
            ..Placement::default()
        };
        let output = (1920, 1080);
        assert_eq!(
            window_area(&place(10, 40, 600, 400), 2, output),
            Some(Rect::new(8, 38, 604, 404))
        );
        assert_eq!(
            window_area(&place(0, 0, 1920, 1080), 2, output),
            Some(Rect::new(0, 0, 1920, 1080))
        );
        assert_eq!(
            window_area(&place(1800, -100, 400, 300), 2, output),
            Some(Rect::new(1798, 0, 122, 202))
        );
        assert_eq!(window_area(&place(10, 40, 20, 400), 2, output), None);
        assert_eq!(window_area(&place(3000, 40, 600, 400), 2, output), None);
    }

    #[test]
    fn glitch_erases_over_time_and_ends() {
        let early = glitch(10.0, 1).map(|fx| fx.erase);
        let late = glitch(DURATION - 10.0, 1).map(|fx| fx.erase);
        assert_eq!(early, Some(0.0));
        assert!(late.is_some_and(|erase| erase > 0.9), "{late:?}");
        assert!(glitch(DURATION, 1).is_none());
    }
}
