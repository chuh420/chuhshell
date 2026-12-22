use platform::{
    CaptureId, Damage, Edges, InputRegion, KeyboardMode, Layer, LayerConfig, OutputId, Platform,
    SurfaceId,
};
use ui::{Glitch, anim::Millis};

const DURATION: Millis = 300.0;
const HOLD: Millis = 40.0;
const PATIENCE: Millis = 150.0;

fn layer_config(output: OutputId) -> LayerConfig {
    LayerConfig {
        namespace: "material-shatter".into(),
        layer: Layer::Top,
        anchor: Edges {
            top: true,
            bottom: true,
            left: true,
            right: true,
        },
        margin_top: 0,
        margin_right: 0,
        margin_bottom: 0,
        margin_left: 0,
        width: 0,
        height: 0,
        exclusive_zone: 0,
        keyboard: KeyboardMode::None,
        input: InputRegion::Empty,
        output: Some(output),
    }
}

#[derive(Default)]
pub struct Shatter {
    surface: Option<SurfaceId>,
    output: Option<OutputId>,
    capture: Option<CaptureId>,
    size: Option<(u32, u32)>,
    frame: Option<(u32, u32, Vec<u8>)>,
    image: Vec<u8>,
    post: Vec<u8>,
    requested: Millis,
    start: Option<Millis>,
    last: Option<Glitch>,
    seed: u64,
    workspace: Option<i32>,
}

pub fn crop(frame: &[u8], width: u32, height: u32, size: (u32, u32)) -> Option<Vec<u8>> {
    let (w, h) = size;
    if w == 0 || h == 0 || width < w || height < h {
        return None;
    }
    let skip = (height - h) as usize;
    let row = width as usize * 4;
    let keep = w as usize * 4;
    let mut out = Vec::with_capacity(keep * h as usize);
    for y in 0..h as usize {
        let at = (skip + y) * row;
        out.extend_from_slice(frame.get(at..at + keep)?);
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

impl Shatter {
    pub fn owns(&self, surface: SurfaceId) -> bool {
        self.surface == Some(surface)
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
        if previous.is_none_or(|id| id == workspace) || !left_windows {
            return;
        }
        if self.surface.is_some() && self.start.is_none() && now - self.requested > PATIENCE {
            self.finish(platform);
        }
        if !crate::cyber::active() || !platform.can_capture() || self.surface.is_some() {
            return;
        }
        let Some(output) = output else {
            return;
        };
        let Some(capture) = platform.capture(output, None) else {
            return;
        };
        self.surface = Some(platform.create_layer_surface(&layer_config(output)));
        self.output = Some(output);
        self.capture = Some(capture);
        self.requested = now;
        self.seed = (now as u64).wrapping_mul(0x9e37_79b9) ^ workspace as u64;
    }

    pub fn configure(&mut self, platform: &mut Platform, width: u32, height: u32, now: Millis) {
        self.size = Some((width, height));
        self.begin(platform, now);
    }

    pub fn captured(&mut self, platform: &mut Platform, id: CaptureId, now: Millis) -> bool {
        if self.capture != Some(id) {
            return false;
        }
        self.capture = None;
        match platform.take_capture(id) {
            Some(capture) => {
                self.frame = Some((capture.width, capture.height, capture.pixels));
                self.begin(platform, now);
            }
            None => self.finish(platform),
        }
        true
    }

    pub fn failed(&mut self, platform: &mut Platform, id: CaptureId) -> bool {
        if self.capture != Some(id) {
            return false;
        }
        self.capture = None;
        self.finish(platform);
        true
    }

    fn begin(&mut self, platform: &mut Platform, now: Millis) {
        if self.start.is_some() {
            return;
        }
        let (Some(size), Some((width, height, frame))) = (self.size, self.frame.take()) else {
            return;
        };
        match crop(&frame, width, height, size) {
            Some(image) => {
                self.image = image;
                self.start = Some(now);
                self.last = None;
                self.draw(platform, now);
            }
            None => self.finish(platform),
        }
    }

    pub fn draw(&mut self, platform: &mut Platform, now: Millis) {
        let Some(surface) = self.surface else {
            return;
        };
        let Some(start) = self.start else {
            if now - self.requested > PATIENCE {
                self.finish(platform);
            }
            return;
        };
        let Some((width, height)) = self.size else {
            return;
        };
        let Some(fx) = glitch(now - start, self.seed) else {
            self.finish(platform);
            return;
        };
        if self.last == Some(fx) {
            platform.schedule_frame(surface);
            return;
        }
        ui::glitch::apply(
            &self.image,
            &mut self.post,
            width as usize,
            height as usize,
            &fx,
        );
        let full = Damage::full(width as i32, height as i32);
        platform.present(surface, &self.post, &full, true);
        self.last = Some(fx);
    }

    pub fn closed(&mut self, surface: SurfaceId) {
        if self.owns(surface) {
            self.surface = None;
            self.reset();
        }
    }

    fn reset(&mut self) {
        self.output = None;
        self.capture = None;
        self.size = None;
        self.frame = None;
        self.image = Vec::new();
        self.post = Vec::new();
        self.start = None;
        self.last = None;
        crate::memory::trim();
    }

    fn finish(&mut self, platform: &mut Platform) {
        if let Some(surface) = self.surface.take() {
            platform.destroy_surface(surface);
        }
        self.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_keeps_the_bottom_rows() {
        let frame: Vec<u8> = (0..3 * 2 * 4).map(|value| value as u8).collect();
        let out = crop(&frame, 2, 3, (1, 2));
        assert_eq!(out, Some(vec![8, 9, 10, 11, 16, 17, 18, 19]));
        assert_eq!(crop(&frame, 2, 3, (3, 1)), None);
        assert_eq!(crop(&frame, 2, 3, (0, 1)), None);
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
