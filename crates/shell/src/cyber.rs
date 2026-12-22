use ui::{
    Color, Glitch, Node, NodeId, Paint, PathPaint, RectPaint, TextEngine, TextSpec, Tree,
    glitch::Rng, widgets::Label,
};

use crate::theme;

pub const PAD: f32 = 16.0;
pub const OPEN_MS: f64 = 420.0;
pub const CLOSE_MS: f64 = 260.0;
pub const BURST_MS: f64 = 280.0;
pub const FRAME_MS: f64 = 42.0;
const TAB: f32 = 13.0;
const CUT_TOP: f32 = 12.0;
const CUT_BOTTOM: f32 = 20.0;
const SHARDS: usize = 6;

pub fn active() -> bool {
    crate::style::current().surfaces == crate::style::Surfaces::Pixel
}

pub fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

pub fn code(text: &str) -> String {
    format!("{:02x}", hash(text) & 0xff)
}

fn tints() -> ([u8; 4], [u8; 4]) {
    (ui::glitch::tint(hot()), ui::glitch::tint(theme::blue()))
}

fn base(seed: u64, now: f64) -> (Glitch, Rng) {
    let frame = (now / FRAME_MS) as u64;
    let seed = seed ^ frame.wrapping_mul(0x2545_f491_4f6c_dd1d);
    let (tint_a, tint_b) = tints();
    (
        Glitch {
            seed,
            tint_a,
            tint_b,
            ..Glitch::default()
        },
        Rng::new(seed ^ 0x51f1),
    )
}

pub fn opening(progress: f32, seed: u64, now: f64) -> Option<Glitch> {
    if progress >= 1.0 {
        return None;
    }
    let t = progress.clamp(0.0, 1.0);
    let (mut glitch, mut rng) = base(seed, now);
    let rest = 1.0 - t;
    let mut amount = rest.powf(1.4);
    if t < 0.75 && rng.unit() < 0.3 {
        amount = amount.max(0.7);
    }
    glitch.amount = amount;
    glitch.split = (7.0 * rest).round();
    glitch.scan = t < 0.92;
    glitch.opacity = if t < 0.1 {
        if rng.unit() < 0.35 { 0.7 } else { 0.0 }
    } else if t < 0.45 && rng.unit() < 0.22 {
        0.0
    } else {
        1.0
    };
    Some(glitch)
}

pub fn closing(progress: f32, seed: u64, now: f64) -> Option<Glitch> {
    let p = (1.0 - progress).clamp(0.0, 1.0);
    let (mut glitch, mut rng) = base(seed, now);
    glitch.amount = (p * 1.3).min(1.0);
    glitch.split = (9.0 * p).round();
    glitch.scan = true;
    glitch.collapse = ((p - 0.45) / 0.55).clamp(0.0, 1.0).powi(2) * 0.97;
    glitch.opacity = if p > 0.8 && rng.unit() < 0.4 {
        0.0
    } else {
        1.0
    };
    Some(glitch)
}

pub fn burst(progress: f32, seed: u64, now: f64) -> Option<Glitch> {
    if progress >= 1.0 {
        return None;
    }
    let rest = 1.0 - progress.clamp(0.0, 1.0);
    let (mut glitch, _) = base(seed, now);
    glitch.amount = rest * 0.9;
    glitch.split = (6.0 * rest).round();
    glitch.scan = rest > 0.2;
    Some(glitch)
}

pub fn tick(progress: f32, seed: u64, now: f64, strength: f32) -> Option<Glitch> {
    if progress >= 1.0 {
        return None;
    }
    let rest = 1.0 - progress.clamp(0.0, 1.0);
    let (mut glitch, _) = base(seed, now);
    glitch.amount = rest * strength;
    glitch.split = (4.0 * rest * strength).round();
    Some(glitch)
}

pub struct Frame {
    pub root: NodeId,
    tab: NodeId,
    label: Label,
    shards: Vec<NodeId>,
    name: String,
}

fn rect(tree: &mut Tree, parent: NodeId, color: Color, radius: f32) -> NodeId {
    tree.add(
        parent,
        Node::rect(0.0, 0.0, 0.0, 0.0, RectPaint::solid(color, radius)),
    )
}

fn put(tree: &mut Tree, node: NodeId, x: f32, y: f32, w: f32, h: f32) {
    tree.set_pos(node, x.round(), y.round());
    tree.set_size(node, w.round().max(0.0), h.round().max(0.0));
}

struct Band {
    top: f32,
    height: f32,
    shift: f32,
}

struct Break {
    bands: [Band; 2],
    gap_x: f32,
    gap_w: f32,
    gap_h: f32,
    shards: [(f32, f32, f32, f32); SHARDS],
}

fn fracture(name: &str, w: f32, h: f32) -> Break {
    let mut rng = Rng::new(hash(name) ^ 0x7f4a);
    let upper_top = (h * (0.16 + rng.unit() * 0.18)).round();
    let upper = Band {
        top: upper_top,
        height: rng.range(20, 42) as f32,
        shift: -(rng.range(7, 12) as f32),
    };
    let lower_top = (h * (0.56 + rng.unit() * 0.18)).round();
    let lower = Band {
        top: lower_top,
        height: rng.range(12, 26) as f32,
        shift: rng.range(4, 7) as f32,
    };
    let gap_w = rng.range(24, 40) as f32;
    let gap_x = (w * (0.45 + rng.unit() * 0.15))
        .round()
        .min(w - CUT_BOTTOM - gap_w - 8.0);
    let gap_h = rng.range(5, 8) as f32;
    let shards = [
        (gap_x + 4.0, h + 5.0, gap_w - 10.0, gap_h + 2.0),
        (gap_x + gap_w * 0.55, h + 15.0, 10.0, 6.0),
        (gap_x - 12.0, h + 10.0, 6.0, 6.0),
        (
            upper.shift - 14.0,
            upper.top + upper.height - 12.0,
            9.0,
            8.0,
        ),
        (upper.shift - 24.0, upper.top + upper.height - 2.0, 5.0, 5.0),
        (
            upper.shift - 12.0,
            upper.top + 2.0,
            7.0,
            (upper.height * 0.4).max(6.0),
        ),
    ];
    Break {
        bands: [upper, lower],
        gap_x,
        gap_w,
        gap_h,
        shards,
    }
}

fn outline(w: f32, h: f32, cut: &Break) -> Vec<(f32, f32)> {
    let [upper, lower] = &cut.bands;
    let mut right = vec![(CUT_TOP, 0.0), (w, 0.0)];
    for band in [upper, lower] {
        right.push((w, band.top));
        right.push((w + band.shift, band.top));
        right.push((w + band.shift, band.top + band.height));
        right.push((w, band.top + band.height));
    }
    right.push((w, h - CUT_BOTTOM));
    right.push((w - CUT_BOTTOM, h));
    right.push((cut.gap_x + cut.gap_w, h));
    right.push((cut.gap_x + cut.gap_w, h - cut.gap_h));
    right.push((cut.gap_x, h - cut.gap_h));
    right.push((cut.gap_x, h));
    right.push((0.0, h));
    for band in [lower, upper] {
        right.push((0.0, band.top + band.height));
        right.push((band.shift, band.top + band.height));
        right.push((band.shift, band.top));
        right.push((0.0, band.top));
    }
    right.push((0.0, CUT_TOP));
    right
}

impl Frame {
    pub fn new(tree: &mut Tree, engine: &mut TextEngine, parent: NodeId) -> Self {
        let root = tree.add(
            parent,
            Node::new(0.0, 0.0, 0.0, 0.0).with_paint(Paint::Path(PathPaint::default())),
        );
        let tab = rect(tree, root, hot(), 4.0);
        let label = Label::new(
            tree,
            engine,
            tab,
            TextSpec::plain("", theme::font(), 9.0, theme::bg()),
        );
        let shards = (0..SHARDS)
            .map(|_| {
                tree.add(
                    root,
                    Node::rect(
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        RectPaint::solid(theme::bg(), 0.0).bordered(theme::line(), 2.0),
                    ),
                )
            })
            .collect();
        Self {
            root,
            tab,
            label,
            shards,
            name: String::new(),
        }
    }

    pub fn set_visible(&self, tree: &mut Tree, visible: bool) {
        tree.set_visible(self.root, visible);
    }

    pub fn set_name(&mut self, tree: &mut Tree, engine: &mut TextEngine, name: &str) {
        if self.name == name {
            return;
        }
        self.name = name.to_string();
        let text = if name.is_empty() {
            String::new()
        } else {
            format!("▚ {name}_{}", code(name))
        };
        self.label.set_spec(
            engine,
            TextSpec::plain(&text, theme::font(), 9.0, theme::bg()),
        );
        self.label.sync(tree);
    }

    pub fn layout(&mut self, tree: &mut Tree, w: f32, h: f32) {
        let p = PAD;
        let cut = fracture(&self.name, w, h);
        let points = outline(w, h, &cut)
            .into_iter()
            .map(|(x, y)| (x + p, y + p))
            .collect();
        tree.set_pos(self.root, -p, -p);
        tree.set_size(self.root, w + p * 2.0, h + p * 2.0);
        let paint = PathPaint {
            points,
            stroke: theme::line(),
            width: 2.0,
            fill: theme::bg(),
            fill_to: None,
            closed: true,
        };
        let same = tree
            .get(self.root)
            .is_some_and(|node| matches!(&node.paint, Paint::Path(old) if *old == paint));
        if !same && let Some(node) = tree.get_mut(self.root) {
            node.paint = Paint::Path(paint);
        }
        let label_w = self.label.implicit_width().ceil();
        let label_h = self.label.implicit_height().ceil();
        let tab_w = if self.name.is_empty() {
            0.0
        } else {
            label_w + 14.0
        };
        tree.set_fill(self.tab, hot());
        put(tree, self.tab, p + 22.0, p - TAB, tab_w, TAB);
        self.label
            .place(tree, 7.0, ((TAB - label_h) / 2.0).round(), label_w, label_h);
        for (node, (x, y, sw, sh)) in self.shards.iter().zip(cut.shards) {
            tree.set_fill(*node, theme::bg());
            tree.set_border(*node, theme::line(), 2.0);
            put(tree, *node, p + x, p + y, sw, sh);
        }
    }
}

pub enum Effect {
    None,
    Glitch(Glitch),
    Settle,
}

pub struct Pulse {
    burst: Option<(f64, f64, f32)>,
    glitching: bool,
    seed: u64,
}

impl Pulse {
    pub fn new(name: &str) -> Self {
        Self {
            burst: None,
            glitching: false,
            seed: hash(name),
        }
    }

    pub fn kick(&mut self, now: f64, length: f64, strength: f32) {
        if active() {
            self.burst = Some((now, length, strength));
        }
    }

    pub fn running(&self) -> bool {
        self.burst.is_some() || self.glitching
    }

    pub fn effect(&mut self, now: f64) -> Effect {
        if let Some((start, length, strength)) = self.burst {
            let progress = ((now - start) / length.max(1.0)).clamp(0.0, 1.0) as f32;
            if let Some(glitch) = tick(progress, self.seed, now, strength) {
                self.glitching = true;
                return Effect::Glitch(glitch);
            }
            self.burst = None;
        }
        if std::mem::take(&mut self.glitching) {
            return Effect::Settle;
        }
        Effect::None
    }
}

#[allow(clippy::too_many_arguments)]
pub fn present(
    platform: &mut platform::Platform,
    surface: platform::SurfaceId,
    canvas: &mut ui::Canvas,
    tree: &mut Tree,
    engine: &mut TextEngine,
    mut damage: platform::Damage,
    running: bool,
    pulse: &mut Pulse,
    now: f64,
) -> Option<bool> {
    let full = platform::Damage::full(canvas.width() as i32, canvas.height() as i32);
    match pulse.effect(now) {
        Effect::Glitch(glitch) => {
            if !damage.is_empty() {
                canvas.render(tree, engine, &damage);
            }
            return Some(platform.present(surface, canvas.glitched(&glitch), &full, true));
        }
        Effect::Settle => {
            canvas.release_post();
            damage = full;
        }
        Effect::None => {}
    }
    if damage.is_empty() {
        return None;
    }
    canvas.render(tree, engine, &damage);
    Some(platform.present(surface, canvas.data(), &damage, running))
}

pub fn hot() -> Color {
    theme::green()
}
