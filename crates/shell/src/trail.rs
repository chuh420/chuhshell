use std::path::PathBuf;

use platform::{
    Damage, Edges, InputRegion, KeyboardMode, Layer, LayerConfig, OutputId, Platform, Rect,
    SurfaceId,
};
use services::cursors::{self, Image, PREVIEW_SHAPES};
use ui::{anim::Millis, glitch::Rng};

const STAGE: Millis = 44.0;
const LINGER: Millis = 4000.0;
const OPACITY: [f32; 5] = [0.62, 0.5, 0.38, 0.26, 0.14];
const VARIANTS: u64 = 3;
const MOST: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub theme: PathBuf,
    pub size: u32,
    pub colors: [[u8; 3]; 3],
}

struct Sprite {
    width: i32,
    height: i32,
    pixels: Vec<u8>,
}

struct Shape {
    look: Look,
    origin: (i32, i32),
    sprites: Vec<Sprite>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mark {
    x: i32,
    y: i32,
    sprite: usize,
}

struct Echo {
    x: i32,
    y: i32,
    born: Millis,
    variant: usize,
}

struct Screen {
    surface: SurfaceId,
    output: OutputId,
    size: Option<(i32, i32)>,
    canvas: Vec<u8>,
    drawn: Vec<Mark>,
}

#[derive(Default)]
pub struct Trail {
    shape: Option<Shape>,
    screen: Option<Screen>,
    echoes: Vec<Echo>,
    count: u64,
    used: Millis,
}

fn layer_config(output: OutputId) -> LayerConfig {
    LayerConfig {
        namespace: "material-trail".into(),
        layer: Layer::Overlay,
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
        exclusive_zone: -1,
        keyboard: KeyboardMode::None,
        input: InputRegion::Empty,
        output: Some(output),
    }
}

fn unit(size: u32) -> i32 {
    (size as f32 / 24.0).round().max(1.0) as i32
}

fn pad(size: u32) -> i32 {
    unit(size) * 6
}

fn tint(colors: &[[u8; 3]; 3], stage: usize) -> [f32; 3] {
    let at = stage as f32 * 2.0 / (OPACITY.len() - 1) as f32;
    let from = (at as usize).min(1);
    let part = at - from as f32;
    std::array::from_fn(|channel| {
        let a = colors[from][channel] as f32;
        let b = colors[from + 1][channel] as f32;
        a + (b - a) * part
    })
}

fn sprite(image: &Image, look: &Look, stage: usize, variant: u64) -> Sprite {
    let unit = unit(look.size);
    let pad = pad(look.size);
    let (width, height) = (image.width as i32, image.height as i32);
    let full = width + pad * 2;
    let color = tint(&look.colors, stage);
    let decay = stage as f32 / (OPACITY.len() - 1) as f32;
    let mut rng = Rng::new((stage as u64 + 1) << 8 ^ (variant + 1).wrapping_mul(0x9e37_79b9));
    let mut pixels = vec![0; (full * height * 4) as usize];
    let mut y = 0;
    while y < height {
        let tall = rng.range(2, 5) * unit;
        let torn = rng.unit() < 0.25 + 0.5 * decay;
        let gone = rng.unit() < 0.45 * decay * decay;
        let reach = 1 + (decay * 4.0).round() as i32;
        let shift = if torn {
            rng.range(-reach, reach) * unit
        } else {
            0
        };
        for row in y..(y + tall).min(height) {
            if gone {
                continue;
            }
            for x in 0..width {
                let source = image.pixels[(row * width + x) as usize];
                let alpha = (source >> 24) as f32;
                if alpha == 0.0 {
                    continue;
                }
                let light = [16, 8, 0]
                    .iter()
                    .map(|bits| ((source >> bits) & 0xff) as f32)
                    .fold(0.0, f32::max)
                    / alpha;
                let cover = alpha / 255.0 * OPACITY[stage] * (0.6 + 0.4 * light.min(1.0));
                let at = ((row * full + x + pad + shift) * 4) as usize;
                for channel in 0..3 {
                    pixels[at + channel] = (color[channel] * cover).round() as u8;
                }
                pixels[at + 3] = (255.0 * cover).round() as u8;
            }
        }
        y += tall;
    }
    Sprite {
        width: full,
        height,
        pixels,
    }
}

impl Shape {
    fn new(look: Look, image: &Image) -> Self {
        let sprites = (0..OPACITY.len())
            .flat_map(|stage| (0..VARIANTS).map(move |variant| (stage, variant)))
            .map(|(stage, variant)| sprite(image, &look, stage, variant))
            .collect();
        Self {
            origin: (
                image.hotspot.0 as i32 + pad(look.size),
                image.hotspot.1 as i32,
            ),
            look,
            sprites,
        }
    }

    fn area(&self, mark: &Mark) -> Rect {
        let sprite = &self.sprites[mark.sprite];
        Rect::new(mark.x, mark.y, sprite.width, sprite.height)
    }
}

fn clear(canvas: &mut [u8], size: (i32, i32), area: Rect) {
    let area = area.intersect(&Rect::new(0, 0, size.0, size.1));
    for y in area.y..area.bottom() {
        let from = ((y * size.0 + area.x) * 4) as usize;
        let to = from + area.width as usize * 4;
        canvas[from..to].fill(0);
    }
}

fn blend(canvas: &mut [u8], size: (i32, i32), sprite: &Sprite, x: i32, y: i32) {
    let area =
        Rect::new(x, y, sprite.width, sprite.height).intersect(&Rect::new(0, 0, size.0, size.1));
    for row in area.y..area.bottom() {
        for column in area.x..area.right() {
            let from = (((row - y) * sprite.width + column - x) * 4) as usize;
            let source = &sprite.pixels[from..from + 4];
            if source[3] == 0 {
                continue;
            }
            let to = ((row * size.0 + column) * 4) as usize;
            let rest = 255 - source[3] as u32;
            for (under, over) in canvas[to..to + 4].iter_mut().zip(source) {
                *under = (*over as u32 + (*under as u32 * rest + 127) / 255).min(255) as u8;
            }
        }
    }
}

impl Trail {
    pub fn owns(&self, surface: SurfaceId) -> bool {
        self.screen
            .as_ref()
            .is_some_and(|screen| screen.surface == surface)
    }

    fn load(&mut self, look: Look) -> bool {
        if self.shape.as_ref().is_some_and(|shape| shape.look == look) {
            return true;
        }
        self.shape = cursors::load_shape(&look.theme, PREVIEW_SHAPES[0], look.size)
            .map(|image| Shape::new(look, &image));
        self.shape.is_some()
    }

    pub fn add(
        &mut self,
        platform: &mut Platform,
        output: OutputId,
        points: &[(i32, i32)],
        look: Look,
        now: Millis,
    ) {
        if self
            .screen
            .as_ref()
            .is_some_and(|screen| screen.output != output)
        {
            self.stop(platform);
        }
        if self.shape.as_ref().is_none_or(|shape| shape.look != look) {
            self.echoes.clear();
            self.draw(platform, now);
        }
        if !self.load(look) {
            return;
        }
        self.used = now;
        for &(x, y) in points {
            self.count += 1;
            self.echoes.push(Echo {
                x,
                y,
                born: now,
                variant: (self.count % VARIANTS) as usize,
            });
        }
        let extra = self.echoes.len().saturating_sub(MOST);
        self.echoes.drain(..extra);
        match &self.screen {
            Some(screen) if platform.frame_pending(screen.surface) => {}
            Some(_) => self.draw(platform, now),
            None => {
                self.screen = Some(Screen {
                    surface: platform.create_layer_surface(&layer_config(output)),
                    output,
                    size: None,
                    canvas: Vec::new(),
                    drawn: Vec::new(),
                });
            }
        }
    }

    pub fn configure(&mut self, platform: &mut Platform, width: u32, height: u32, now: Millis) {
        if let Some(screen) = &mut self.screen {
            screen.size = Some((width as i32, height as i32));
            screen.canvas = vec![0; width as usize * height as usize * 4];
            screen.drawn.clear();
        }
        self.draw(platform, now);
    }

    pub fn draw(&mut self, platform: &mut Platform, now: Millis) {
        self.echoes
            .retain(|echo| now - echo.born < STAGE * OPACITY.len() as f64);
        let (Some(screen), Some(shape)) = (&mut self.screen, &self.shape) else {
            return;
        };
        let Some(size) = screen.size else {
            return;
        };
        let marks: Vec<Mark> = self
            .echoes
            .iter()
            .map(|echo| {
                let stage = (((now - echo.born) / STAGE) as usize).min(OPACITY.len() - 1);
                Mark {
                    x: echo.x - shape.origin.0,
                    y: echo.y - shape.origin.1,
                    sprite: stage * VARIANTS as usize + echo.variant,
                }
            })
            .collect();
        if marks == screen.drawn {
            if !marks.is_empty() {
                platform.schedule_frame(screen.surface);
            }
            return;
        }
        let mut damage = Damage::default();
        for mark in &screen.drawn {
            let area = shape.area(mark);
            clear(&mut screen.canvas, size, area);
            damage.add(area);
        }
        for mark in &marks {
            blend(
                &mut screen.canvas,
                size,
                &shape.sprites[mark.sprite],
                mark.x,
                mark.y,
            );
            damage.add(shape.area(mark));
        }
        let more = !marks.is_empty();
        if platform.present(screen.surface, &screen.canvas, &damage, more) {
            screen.drawn = marks;
        } else {
            for mark in &marks {
                clear(&mut screen.canvas, size, shape.area(mark));
            }
            platform.schedule_frame(screen.surface);
        }
    }

    pub fn next_deadline(&self) -> Option<Millis> {
        self.screen.as_ref().map(|_| self.used + LINGER)
    }

    pub fn poll(&mut self, platform: &mut Platform, now: Millis) {
        if self.next_deadline().is_some_and(|deadline| deadline <= now) {
            self.stop(platform);
        }
    }

    pub fn stop(&mut self, platform: &mut Platform) {
        self.echoes.clear();
        if let Some(screen) = self.screen.take() {
            platform.destroy_surface(screen.surface);
            crate::memory::trim();
        }
    }

    pub fn closed(&mut self, surface: SurfaceId) {
        if self.owns(surface) {
            self.screen = None;
            self.echoes.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look() -> Look {
        Look {
            theme: PathBuf::new(),
            size: 24,
            colors: [[0, 200, 255], [255, 200, 0], [255, 0, 80]],
        }
    }

    fn image() -> Image {
        Image {
            width: 12,
            height: 20,
            hotspot: (2, 3),
            delay: 0,
            pixels: vec![0xffff_ffff; 240],
        }
    }

    #[test]
    fn sprites_stay_premultiplied_and_fade() {
        let shape = Shape::new(look(), &image());
        assert_eq!(shape.sprites.len(), OPACITY.len() * VARIANTS as usize);
        let strongest = |sprite: &Sprite| {
            sprite
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .inspect(|px| assert!(px[..3].iter().all(|value| *value <= px[3])))
                .map(|px| px[3])
                .max()
        };
        let fresh = strongest(&shape.sprites[0]);
        let old = strongest(&shape.sprites[shape.sprites.len() - 1]);
        assert!(fresh > old, "{fresh:?} {old:?}");
    }

    #[test]
    fn tints_run_through_the_three_colors() {
        let colors = look().colors;
        assert_eq!(tint(&colors, 0), [0.0, 200.0, 255.0]);
        assert_eq!(tint(&colors, 2), [255.0, 200.0, 0.0]);
        assert_eq!(tint(&colors, 4), [255.0, 0.0, 80.0]);
    }

    #[test]
    fn marks_clip_to_the_screen_and_clear() {
        let shape = Shape::new(look(), &image());
        let size = (30, 30);
        let mut canvas = vec![0; 30 * 30 * 4];
        for at in [(-10, -5), (20, 25), (5, 5), (90, 90)] {
            blend(&mut canvas, size, &shape.sprites[0], at.0, at.1);
        }
        assert!(canvas.iter().any(|value| *value > 0));
        clear(&mut canvas, size, Rect::new(-20, -20, 90, 90));
        assert!(canvas.iter().all(|value| *value == 0));
    }
}
