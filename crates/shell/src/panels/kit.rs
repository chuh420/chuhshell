use ui::{
    Color, Node, NodeId, RectPaint, TextEngine, TextSpec, Tree,
    anim::{Easing, Flick, Millis, Tween},
    input::{AreaId, Input, MouseArea},
    layout::{Slot, center},
    widgets::{Chip, ChipStyle, Label},
};

use crate::theme::{self};

fn plain() -> bool {
    crate::style::current().surfaces == crate::style::Surfaces::Plain
}

pub fn chip_style() -> ChipStyle {
    if crate::cyber::active() {
        return ChipStyle {
            family: crate::theme::font(),
            hover: theme::surface(),
            rest: theme::bg(),
            border: theme::line(),
            selected: Some(crate::cyber::hot()),
        };
    }
    if plain() {
        return ChipStyle {
            family: crate::theme::icons(),
            hover: theme::surface(),
            rest: theme::bg(),
            border: theme::line(),
            selected: Some(theme::text()),
        };
    }
    ChipStyle {
        family: crate::theme::icons(),
        hover: theme::elevated(),
        rest: theme::surface(),
        border: Color::TRANSPARENT,
        selected: None,
    }
}

const SCROLLBAR: Color = Color::rgb(0xb8b8b8);

pub fn label(
    tree: &mut Tree,
    engine: &mut TextEngine,
    parent: NodeId,
    text: &str,
    size: f32,
    color: Color,
) -> Label {
    Label::new(
        tree,
        engine,
        parent,
        TextSpec::plain(text, crate::theme::font(), size, color),
    )
}

pub fn title(
    tree: &mut Tree,
    engine: &mut TextEngine,
    parent: NodeId,
    glyph: &str,
    text: &str,
    kanji: &str,
) -> Label {
    if plain() {
        let mut name = ui::Span::new(text.to_lowercase(), crate::theme::font(), 15.0);
        name.weight = ui::Weight::Medium;
        let spec = TextSpec {
            spans: vec![name],
            color: theme::text(),
            elide_width: None,
            wrap_width: None,
            max_lines: None,
        };
        return Label::new(tree, engine, parent, spec);
    }
    let mut icon = ui::Span::new(glyph, crate::theme::icons(), 17.0);
    icon.color = Some(theme::green());
    let mut name = ui::Span::new(format!("  {text}"), crate::theme::font(), 18.0);
    name.weight = ui::Weight::Medium;
    let mut spec = TextSpec {
        spans: vec![icon, name],
        color: theme::text(),
        elide_width: None,
        wrap_width: None,
        max_lines: None,
    };
    crate::decor::suffix(&mut spec, kanji);
    Label::new(tree, engine, parent, spec)
}

pub fn plate(tree: &mut Tree, parent: NodeId) -> NodeId {
    if crate::cyber::active() {
        let node = tree.add(
            parent,
            Node::rect(
                0.0,
                0.0,
                0.0,
                0.0,
                RectPaint::solid(Color::TRANSPARENT, 14.0).bordered(theme::line(), 1.0),
            ),
        );
        tree.lower(node);
        return node;
    }
    if plain() {
        let node = tree.add(
            parent,
            Node::rect(0.0, 0.0, 0.0, 0.0, RectPaint::solid(theme::line(), 0.0)),
        );
        tree.lower(node);
        return node;
    }
    let node = tree.add(
        parent,
        Node::rect(
            0.0,
            0.0,
            0.0,
            0.0,
            RectPaint::solid(theme::surface(), 14.0).bordered(theme::line().with_alpha(0.55), 0.8),
        ),
    );
    tree.lower(node);
    node
}

pub fn place_plate(tree: &mut Tree, node: NodeId, top: f32, bottom: f32, width: f32) {
    if plain() {
        tree.set_pos(node, 0.0, (top - PLATE).round());
        tree.set_size(node, width, 1.0);
        return;
    }
    tree.set_pos(node, -PLATE, top - PLATE);
    tree.set_size(
        node,
        width + PLATE * 2.0,
        (bottom - top + PLATE * 2.0).max(0.0),
    );
}

pub const PLATE: f32 = 9.0;

pub fn icon_label(
    tree: &mut Tree,
    engine: &mut TextEngine,
    parent: NodeId,
    text: &str,
    size: f32,
    color: Color,
) -> Label {
    Label::new(
        tree,
        engine,
        parent,
        TextSpec::plain(text, crate::theme::icons(), size, color),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn chip(
    tree: &mut Tree,
    input: &mut Input,
    engine: &mut TextEngine,
    parent: NodeId,
    text: &str,
    ink: Color,
    compact: bool,
    icon_size: Option<f32>,
) -> Chip {
    Chip::new(
        tree,
        input,
        engine,
        parent,
        &chip_style(),
        text,
        ink,
        compact,
        icon_size,
    )
}

pub fn fit(slot: Slot, size: f32) -> (f32, f32) {
    let size = size.min(slot.size);
    (slot.pos + center(slot.size, size), size)
}

pub fn place_label(tree: &mut Tree, label: &mut Label, x: f32, slot: Slot, width: f32) {
    let (y, height) = fit(slot, label.implicit_height().ceil());
    label.place(tree, x, y, width, height);
}

pub fn place_chip(tree: &mut Tree, chip: &mut Chip, x: f32, slot: Slot) {
    let (y, height) = fit(slot, chip.implicit_height().ceil());
    let width = chip.implicit_width().ceil();
    chip.place_sized(tree, x, y, width, height);
}

pub fn rect(tree: &mut Tree, parent: NodeId, color: Color, radius: f32) -> NodeId {
    tree.add(
        parent,
        Node::rect(
            0.0,
            0.0,
            0.0,
            0.0,
            RectPaint {
                color,
                radius,
                ..RectPaint::default()
            },
        ),
    )
}

pub fn card(tree: &mut Tree, parent: NodeId, radius: f32) -> NodeId {
    if crate::cyber::active() {
        let node = rect(tree, parent, theme::bg(), radius);
        set_border(tree, node, theme::line(), 1.0);
        return node;
    }
    if plain() {
        let node = rect(tree, parent, theme::bg(), 0.0);
        set_border(tree, node, theme::line(), 1.0);
        return node;
    }
    rect(tree, parent, theme::surface(), radius)
}

pub fn well() -> Color {
    if plain() {
        theme::bg()
    } else {
        theme::surface()
    }
}

pub fn set_border(tree: &mut Tree, node: NodeId, color: Color, width: f32) {
    let changed = tree.get(node).is_some_and(|node| {
        matches!(&node.paint, ui::Paint::Rect(rect) if rect.border_color != color || rect.border_width != width)
    });
    if changed
        && let Some(node) = tree.get_mut(node)
        && let ui::Paint::Rect(rect) = &mut node.paint
    {
        rect.border_color = color;
        rect.border_width = width;
    }
}

pub struct Scroller {
    pub view: NodeId,
    pub content: NodeId,
    pub area: AreaId,
    bar: NodeId,
    bar_area: AreaId,
    scroll: Flick,
    bar_opacity: Tween<f32>,
    hide_at: Option<Millis>,
    has_bar: bool,
    height: f32,
    width: f32,
    content_height: f32,
    enter: Tween<f32>,
    entered: bool,
}

impl Scroller {
    pub fn new(tree: &mut Tree, input: &mut Input, parent: NodeId, has_bar: bool) -> Self {
        let mut view_node = Node::new(0.0, 0.0, 0.0, 0.0);
        view_node.clip = true;
        let view = tree.add(parent, view_node);
        let mut mouse = MouseArea::hover_handler(view);
        mouse.wheel = true;
        let area = input.add(mouse);
        let content = tree.add(view, Node::new(0.0, 0.0, 0.0, 0.0));
        let bar = tree.add(
            view,
            Node::rect(
                0.0,
                0.0,
                6.0,
                0.0,
                RectPaint {
                    color: SCROLLBAR,
                    radius: 3.0,
                    ..RectPaint::default()
                },
            ),
        );
        let bar_area = input.add(MouseArea::hover_handler(bar));
        Self {
            view,
            content,
            area,
            bar,
            bar_area,
            scroll: Flick::new(0.0),
            bar_opacity: Tween::new(0.0, 200.0, Easing::Linear),
            hide_at: None,
            has_bar,
            height: 0.0,
            width: 0.0,
            content_height: 0.0,
            enter: Tween::new(0.0, 560.0, Easing::Linear),
            entered: false,
        }
    }

    pub fn areas(&self) -> [AreaId; 2] {
        [self.area, self.bar_area]
    }

    pub fn place(
        &mut self,
        tree: &mut Tree,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        content_height: f32,
    ) {
        self.width = width;
        self.height = height;
        self.content_height = content_height;
        tree.set_pos(self.view, x, y);
        tree.set_size(self.view, width, height);
        tree.set_size(self.content, width, content_height);
    }

    fn max(&self) -> f32 {
        (self.content_height - self.height).max(0.0)
    }

    pub fn value(&self) -> f32 {
        self.scroll.value()
    }

    pub fn jump(&mut self, pos: f32) {
        self.scroll.jump(pos.clamp(0.0, self.max()));
    }

    pub fn wheel(&mut self, delta: i32, now: Millis) {
        let max = self.max();
        self.scroll.wheel(now, delta, 0.0, max);
    }

    pub fn tick(&mut self, tree: &mut Tree, input: &Input, now: Millis) -> bool {
        let max = self.max();
        if self.scroll.target() > max {
            let value = self.scroll.value().min(max);
            self.scroll.jump(value);
        }
        let mut running = self.scroll.tick(now);
        if !self.entered {
            self.entered = true;
            self.enter.start(now, 0.0, 1.0);
        }
        running |= self.enter.tick(now);
        tree.set_cascade(self.content, self.enter.value());
        tree.set_pos(self.content, 0.0, -self.scroll.value().round());
        let scrollable = self.has_bar && self.content_height > self.height;
        if scrollable && (self.scroll.is_running() || input.contains_mouse(self.bar_area)) {
            self.bar_opacity.jump(0.75);
            self.hide_at = Some(now + 450.0);
        } else if let Some(at) = self.hide_at
            && at <= now
        {
            self.hide_at = None;
            let from = self.bar_opacity.value();
            self.bar_opacity.start(now, from, 0.0);
        }
        running |= self.hide_at.is_some();
        running |= self.bar_opacity.tick(now);
        if scrollable {
            let available = self.height - 4.0;
            let size = (self.height / self.content_height).clamp(0.0, 1.0);
            let position = self.scroll.value() / self.content_height;
            tree.set_pos(self.bar, self.width - 8.0, 2.0 + position * available);
            tree.set_size(self.bar, 6.0, (size * available).max(6.0));
        }
        tree.set_opacity(
            self.bar,
            if scrollable {
                self.bar_opacity.value()
            } else {
                0.0
            },
        );
        running
    }
}
