use std::cell::Cell;

use platform::Edges;
pub use services::theme::Edge;
use ui::{NodeId, TransformOp, Tree, widgets::Label};

thread_local! {
    static CURRENT: Cell<Edge> = const { Cell::new(Edge::Top) };
}

const SIDE: f64 = 14.0;
const DEBRIS: f64 = 14.0;

pub fn current() -> Edge {
    CURRENT.with(Cell::get)
}

pub fn set(edge: Edge) -> bool {
    CURRENT.with(|cell| cell.replace(edge)) != edge
}

pub fn vertical() -> bool {
    current().vertical()
}

fn px(value: f32) -> i32 {
    (value * crate::theme::scale()).round() as i32
}

pub fn thickness(edge: Edge) -> u32 {
    let bar = crate::style::current().bar;
    let value = if edge.vertical() {
        bar.column
    } else {
        bar.height
    };
    (value * crate::theme::scale()).ceil() as u32
}

pub fn side() -> i32 {
    px(crate::style::current().bar.side)
}

pub fn extent(edge: Edge) -> i32 {
    px(crate::style::current().bar.top) + thickness(edge) as i32
}

pub fn inset(edge: Edge) -> f64 {
    let debris = if edge != Edge::Top && crate::cyber::active() {
        DEBRIS
    } else {
        0.0
    };
    crate::style::current().card.top + thickness(edge) as f64 - thickness(Edge::Top) as f64 + debris
}

pub struct Strip {
    pub anchor: Edges,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub left: i32,
    pub width: u32,
    pub height: u32,
}

pub fn strip(edge: Edge) -> Strip {
    let away = px(crate::style::current().bar.top);
    let side = side();
    let depth = thickness(edge);
    let vertical = edge.vertical();
    let margin = |own: Edge, opposite: Edge| {
        if edge == own {
            away
        } else if edge == opposite {
            0
        } else {
            side
        }
    };
    Strip {
        anchor: Edges {
            top: edge != Edge::Bottom,
            bottom: edge != Edge::Top,
            left: edge != Edge::Right,
            right: edge != Edge::Left,
        },
        top: margin(Edge::Top, Edge::Bottom),
        right: margin(Edge::Right, Edge::Left),
        bottom: margin(Edge::Bottom, Edge::Top),
        left: margin(Edge::Left, Edge::Right),
        width: if vertical { depth } else { 0 },
        height: if vertical { 0 } else { depth },
    }
}

pub fn panel(edge: Edge, size: (f64, f64), screen: (f64, f64), anchor: Option<f64>) -> (f64, f64) {
    let (w, h) = size;
    let (sw, sh) = screen;
    let inset = inset(edge);
    let along = |length: f64, available: f64| {
        let end = available - length - SIDE;
        anchor.map_or(end, |anchor| (anchor - length / 2.0).max(SIDE).min(end))
    };
    match edge {
        Edge::Top => (along(w, sw), inset),
        Edge::Bottom => (along(w, sw), (sh - inset - h).max(0.0)),
        Edge::Left => (inset, along(h, sh)),
        Edge::Right => ((sw - inset - w).max(0.0), along(h, sh)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub fn spread(edge: Edge, area: Area) -> (f32, f32) {
    if edge.vertical() {
        (area.h, area.w)
    } else {
        (area.w, area.h)
    }
}

pub fn pivot(edge: Edge, area: Area, scale: f32, anchor: f32) -> f32 {
    let (start, length) = if edge.vertical() {
        (area.y, area.h)
    } else {
        (area.x, area.w)
    };
    ((anchor - start) / (length * scale).max(1.0)).clamp(0.0, 1.0)
}

pub fn grow(edge: Edge, area: Area, scale: f32, along: f32, across: f32, pivot: f32) -> Area {
    let Area { x, y, w, h } = area;
    match edge {
        Edge::Top => Area {
            x: x + (w - along) * scale * pivot,
            y,
            w: along,
            h: across,
        },
        Edge::Bottom => Area {
            x: x + (w - along) * scale * pivot,
            y: y + (h - across) * scale,
            w: along,
            h: across,
        },
        Edge::Left => Area {
            x,
            y: y + (h - along) * scale * pivot,
            w: across,
            h: along,
        },
        Edge::Right => Area {
            x: x + (w - across) * scale,
            y: y + (h - along) * scale * pivot,
            w: across,
            h: along,
        },
    }
}

pub fn toward(edge: Edge, distance: f32) -> TransformOp {
    let (x, y) = match edge {
        Edge::Top => (0.0, -distance),
        Edge::Bottom => (0.0, distance),
        Edge::Left => (-distance, 0.0),
        Edge::Right => (distance, 0.0),
    };
    TransformOp::Translate { x, y }
}

pub fn clearance(edge: Edge, area: Area, scale: f32, screen: (f32, f32)) -> f32 {
    match edge {
        Edge::Top => area.y / scale + area.h,
        Edge::Bottom => (screen.1 - area.y) / scale,
        Edge::Left => area.x / scale + area.w,
        Edge::Right => (screen.0 - area.x) / scale,
    }
}

pub fn inner(edge: Edge, width: f32, height: f32, depth: f32) -> Area {
    match edge {
        Edge::Top => Area {
            x: 0.0,
            y: height - depth,
            w: width,
            h: depth,
        },
        Edge::Bottom => Area {
            x: 0.0,
            y: 0.0,
            w: width,
            h: depth,
        },
        Edge::Left => Area {
            x: width - depth,
            y: 0.0,
            w: depth,
            h: height,
        },
        Edge::Right => Area {
            x: 0.0,
            y: 0.0,
            w: depth,
            h: height,
        },
    }
}

pub fn anchor(tree: &Tree, node: NodeId, side: i32) -> Option<f64> {
    let (width, height) = tree.get(node).map(|node| (node.width, node.height))?;
    let vertical = vertical();
    let mut point = if vertical {
        ui::tiny_skia::Point::from_xy(0.0, height / 2.0)
    } else {
        ui::tiny_skia::Point::from_xy(width / 2.0, 0.0)
    };
    tree.device_transform(node).map_point(&mut point);
    let along = if vertical { point.y } else { point.x };
    Some(along as f64 + side as f64)
}

pub fn snap(value: f32) -> f32 {
    let scale = crate::theme::scale();
    (value * scale).round() / scale
}

pub fn quarter_turn() -> [TransformOp; 1] {
    [TransformOp::Rotate {
        angle: 90.0,
        origin_x: 0.0,
        origin_y: 0.0,
    }]
}

pub fn place_turned(
    tree: &mut Tree,
    label: &mut Label,
    origin: (f32, f32),
    middle: f32,
    top: f32,
    length: f32,
) {
    let height = label.implicit_height().ceil();
    let x = snap(origin.0 + middle + height / 2.0) - origin.0;
    let y = snap(origin.1 + top) - origin.1;
    label.place(tree, x, y, length, height);
    tree.set_transforms(label.node, &quarter_turn());
}

pub fn centered_between(total: f32, length: f32, from: f32, to: f32) -> f32 {
    ((total - length) / 2.0).min(to - length).max(from).round()
}

pub fn words(text: &str) -> Vec<String> {
    text.split([' ', ':', ','])
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: (f64, f64) = (1920.0, 1080.0);

    #[test]
    fn panels_open_next_to_the_bar() {
        let size = (468.0, 492.0);
        assert_eq!(panel(Edge::Top, size, SCREEN, None), (1438.0, 58.0));
        assert_eq!(
            panel(Edge::Bottom, size, SCREEN, Some(960.0)),
            (726.0, 530.0)
        );
        let left = panel(Edge::Left, size, SCREEN, Some(20.0));
        assert_eq!(left, (inset(Edge::Left), 14.0));
        assert!(left.0 > extent(Edge::Left) as f64);
        let right = panel(Edge::Right, size, SCREEN, None);
        assert_eq!(right, (1920.0 - inset(Edge::Right) - 468.0, 574.0));
    }

    #[test]
    fn panels_keep_their_far_side_while_growing() {
        let area = Area {
            x: 100.0,
            y: 200.0,
            w: 300.0,
            h: 400.0,
        };
        for edge in Edge::ALL {
            let (along, across) = spread(edge, area);
            assert_eq!(grow(edge, area, 1.0, along, across, 0.3), area);
        }
        let half = grow(Edge::Bottom, area, 1.0, 300.0, 100.0, 0.5);
        assert_eq!(half.y + half.h, area.y + area.h);
        let half = grow(Edge::Right, area, 1.0, 400.0, 100.0, 0.5);
        assert_eq!(half.x + half.w, area.x + area.w);
        let half = grow(Edge::Left, area, 1.0, 100.0, 50.0, 0.0);
        assert_eq!(
            (half.x, half.y, half.w, half.h),
            (100.0, 200.0, 50.0, 100.0)
        );
    }

    #[test]
    fn strips_leave_the_inner_side_free() {
        let left = strip(Edge::Left);
        assert!(left.anchor.top && left.anchor.bottom && left.anchor.left && !left.anchor.right);
        assert_eq!((left.height, left.right), (0, 0));
        assert_eq!(left.width, thickness(Edge::Left));
        let bottom = strip(Edge::Bottom);
        assert!(bottom.anchor.bottom && !bottom.anchor.top);
        assert_eq!((bottom.width, bottom.top), (0, 0));
    }

    #[test]
    fn clock_splits_into_words() {
        assert_eq!(words("22:49"), ["22", "49"]);
        assert_eq!(words("Sat, 14 Nov"), ["Sat", "14", "Nov"]);
        assert_eq!(centered_between(100.0, 20.0, 0.0, 100.0), 40.0);
        assert_eq!(centered_between(100.0, 20.0, 0.0, 50.0), 30.0);
    }
}
