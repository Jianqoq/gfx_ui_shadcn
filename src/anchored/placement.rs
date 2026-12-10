//! Floating UI 1.8 offset/flip/shift/arrow pipeline used by Base UI 1.6.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Candidate {
    side: Side,
    align: Align,
}
/// A single positioning pass can restart after the scrollport changes the popup size.
/// Floating UI retains its selected candidate and earlier overflow readings across that reset.
#[derive(Default)]
pub(crate) struct FlipTrace {
    candidate: Option<Candidate>,
    index: usize,
    overflows: Vec<(Candidate, [f64; 3])>,
}

impl FlipTrace {
    fn with_current(
        &self,
        candidate: Candidate,
        overflow: [f64; 3],
    ) -> impl Iterator<Item = (Candidate, [f64; 3])> + '_ {
        self.overflows
            .iter()
            .copied()
            .chain([(candidate, overflow)])
    }
}

fn clamp(min: f64, value: f64, max: f64) -> f64 {
    min.max(value.min(max))
}
fn coordinates(a: AnchorRect, s: (f64, f64), c: Candidate, p: Position, rtl: bool) -> (f64, f64) {
    let vertical = c.side.vertical();
    let (mut x, mut y) = match c.side {
        Side::Top => (a.x + a.width / 2.0 - s.0 / 2.0, a.y - s.1),
        Side::Bottom => (a.x + a.width / 2.0 - s.0 / 2.0, a.y + a.height),
        Side::Left => (a.x - s.0, a.y + a.height / 2.0 - s.1 / 2.0),
        Side::Right => (a.x + a.width, a.y + a.height / 2.0 - s.1 / 2.0),
        _ => unreachable!(),
    };
    let alignment = match c.align {
        Align::Start => -1.0,
        Align::End => 1.0,
        Align::Center => 0.0,
    };
    if vertical {
        x += (a.width - s.0) / 2.0 * alignment * if rtl { -1.0 } else { 1.0 };
    } else {
        y += (a.height - s.1) / 2.0 * alignment;
    }
    let across = p.align_offset
        * if c.align == Align::End { -1.0 } else { 1.0 }
        * if rtl && vertical { -1.0 } else { 1.0 };
    match c.side {
        Side::Top => {
            x += across;
            y -= p.side_offset;
        }
        Side::Bottom => {
            x += across;
            y += p.side_offset;
        }
        Side::Left => {
            x -= p.side_offset;
            y += across;
        }
        Side::Right => {
            x += p.side_offset;
            y += across;
        }
        _ => unreachable!(),
    }
    (x, y)
}
fn shift(
    a: AnchorRect,
    s: (f64, f64),
    v: (f64, f64),
    c: Candidate,
    p: Position,
    pad: [f64; 4],
    point: (f64, f64),
) -> (f64, f64) {
    let (mut x, mut y) = point;
    if c.side.vertical() {
        x = clamp(pad[3], x, v.0 - pad[1] - s.0);
        x = x.max(a.x - s.0).min(a.x + a.width);
        let min = a.y - s.1
            + if c.side == Side::Top {
                -p.side_offset
            } else {
                0.0
            };
        let max = a.y
            + a.height
            + if c.side == Side::Bottom {
                p.side_offset
            } else {
                0.0
            };
        if y < min {
            y = min;
        } else if y > max {
            y = max;
        }
    } else {
        y = clamp(pad[0], y, v.1 - pad[2] - s.1);
        y = y.max(a.y - s.1).min(a.y + a.height);
        let min = a.x - s.0
            + if c.side == Side::Left {
                -p.side_offset
            } else {
                0.0
            };
        let max = a.x
            + a.width
            + if c.side == Side::Right {
                p.side_offset
            } else {
                0.0
            };
        if x < min {
            x = min;
        } else if x > max {
            x = max;
        }
    }
    (x, y)
}
fn overflow(
    a: AnchorRect,
    s: (f64, f64),
    v: (f64, f64),
    c: Candidate,
    rtl: bool,
    pad: [f64; 4],
    point: (f64, f64),
) -> [f64; 3] {
    let (x, y) = point;
    let o = [
        pad[0] - y,
        x + s.0 - v.0 + pad[1],
        y + s.1 - v.1 + pad[2],
        pad[3] - x,
    ];
    let (main, mut cross, flip) = match c.side {
        Side::Top => (
            0,
            if c.align == if rtl { Align::End } else { Align::Start } {
                1
            } else {
                3
            },
            a.width > s.0,
        ),
        Side::Bottom => (
            2,
            if c.align == if rtl { Align::End } else { Align::Start } {
                1
            } else {
                3
            },
            a.width > s.0,
        ),
        Side::Left => (
            3,
            if c.align == Align::Start { 2 } else { 0 },
            a.height > s.1,
        ),
        Side::Right => (
            1,
            if c.align == Align::Start { 2 } else { 0 },
            a.height > s.1,
        ),
        _ => unreachable!(),
    };
    if flip {
        cross = (cross + 2) % 4;
    }
    [o[main], o[cross], o[(cross + 2) % 4]]
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Collision {
    #[default]
    Popup,
    Dropdown,
    ContextMenu,
}
pub(crate) struct ResolveInput<'a> {
    pub anchor: AnchorRect,
    pub inline: Option<&'a super::InlineAnchor>,
    pub size: (f64, f64),
    pub viewport: (f64, f64),
    pub position: Position,
    pub direction: Direction,
    pub flow: Direction,
    pub arrow: ArrowGeometry,
    pub collision: Collision,
    pub offsets: Option<&'a PositionOffsets>,
    pub preferred_side: Option<Side>,
}

#[cfg(test)]
pub(crate) fn resolve_arrow(
    a: AnchorRect,
    s: (f64, f64),
    v: (f64, f64),
    p: Position,
    direction: Direction,
    flow: Direction,
    geometry: ArrowGeometry,
) -> Result<ArrowPlacement, GeometryError> {
    ResolveInput {
        anchor: a,
        inline: None,
        size: s,
        viewport: v,
        position: p,
        direction,
        flow,
        arrow: geometry,
        collision: Collision::Popup,
        offsets: None,
        preferred_side: None,
    }
    .resolve()
}

pub(crate) fn resolve_dropdown(
    a: AnchorRect,
    s: (f64, f64),
    v: (f64, f64),
    p: Position,
    direction: Direction,
    flow: Direction,
) -> Result<ArrowPlacement, GeometryError> {
    Collision::Dropdown.resolve_without_arrow(a, s, v, p, direction, flow)
}
impl Collision {
    pub(crate) fn resolve_without_arrow(
        self,
        a: AnchorRect,
        s: (f64, f64),
        v: (f64, f64),
        p: Position,
        direction: Direction,
        flow: Direction,
    ) -> Result<ArrowPlacement, GeometryError> {
        ResolveInput {
            anchor: a,
            inline: None,
            size: s,
            viewport: v,
            position: p,
            direction,
            flow,
            arrow: ArrowGeometry {
                size: (0., 0.),
                client: (s.0.round(), s.1.round()),
            },
            collision: self,
            offsets: None,
            preferred_side: None,
        }
        .resolve()
    }
}
impl ResolveInput<'_> {
    pub fn resolve(self) -> Result<ArrowPlacement, GeometryError> {
        self.resolve_with_flip(&mut FlipTrace::default())
    }

    pub fn resolve_with_flip(self, flip: &mut FlipTrace) -> Result<ArrowPlacement, GeometryError> {
        resolve(self, flip)
    }
}

fn resolve(input: ResolveInput<'_>, flip: &mut FlipTrace) -> Result<ArrowPlacement, GeometryError> {
    let ResolveInput {
        anchor: bounds,
        inline,
        size: s,
        viewport: v,
        position: p,
        direction,
        flow,
        arrow: geometry,
        collision,
        offsets,
        preferred_side,
    } = input;
    let a = bounds;
    let inputs = [
        a.x,
        a.y,
        a.width,
        a.height,
        s.0,
        s.1,
        v.0,
        v.1,
        p.side_offset,
        p.align_offset,
        geometry.size.0,
        geometry.size.1,
        geometry.client.0,
        geometry.client.1,
    ];
    if inputs.iter().any(|n| !n.is_finite())
        || [
            a.width,
            a.height,
            s.0,
            s.1,
            v.0,
            v.1,
            geometry.size.0,
            geometry.size.1,
            geometry.client.0,
            geometry.client.1,
        ]
        .iter()
        .any(|n| *n < 0.0)
    {
        return Err(GeometryError::InvalidInput);
    }
    if ![a.x + a.width, a.y + a.height]
        .iter()
        .all(|n| n.is_finite())
    {
        return Err(GeometryError::Overflow);
    }
    let rtl = flow == Direction::Rtl;
    let initial = Candidate {
        side: preferred_side.unwrap_or(p.side).physical(direction),
        align: p.align,
    };
    let mut candidates = Vec::with_capacity(8);
    candidates.push(initial);
    let context_menu = collision == Collision::ContextMenu;
    if context_menu {
        if p.align != Align::Center {
            candidates.push(Candidate {
                align: p.align.opposite(),
                ..initial
            });
        }
    } else if p.align == Align::Center {
        candidates.push(Candidate {
            side: initial.side.opposite(),
            ..initial
        });
    } else {
        candidates.extend([
            Candidate {
                align: p.align.opposite(),
                ..initial
            },
            Candidate {
                side: initial.side.opposite(),
                ..initial
            },
            Candidate {
                side: initial.side.opposite(),
                align: p.align.opposite(),
            },
        ]);
    }
    let fallback = if initial.side.vertical() {
        if rtl {
            [Side::Left, Side::Right]
        } else {
            [Side::Right, Side::Left]
        }
    } else {
        [Side::Bottom, Side::Top]
    };
    // Select/Menu/Combobox use DROPDOWN_COLLISION_AVOIDANCE, whose fallback axis is none.
    let fallback = &fallback[..if collision == Collision::Popup { 2 } else { 0 }];
    for &side in fallback {
        candidates.push(Candidate {
            side,
            align: p.align,
        });
    }
    if p.align != Align::Center {
        for &side in fallback {
            candidates.push(Candidate {
                side,
                align: p.align.opposite(),
            });
        }
    }
    let mut pad = [5.0; 4];
    match p.side {
        Side::Bottom => pad[0] += 1.0,
        Side::Left => pad[1] += 1.0,
        Side::Top => pad[2] += 1.0,
        Side::Right => pad[3] += 1.0,
        _ => {}
    }
    let fit = |a, candidate, offsets, (x, y)| {
        if context_menu {
            (
                clamp(pad[3], x, v.0 - pad[1] - s.0),
                clamp(pad[0], y, v.1 - pad[2] - s.1),
            )
        } else {
            shift(a, s, v, candidate, offsets, pad, (x, y))
        }
    };
    let flip_pad = pad.map(|n| n + 1.0);
    let before = p.align == Align::Center;
    let mut candidate = flip.candidate.unwrap_or(initial);
    let mut resets = 0;
    let (selected, p, raw, a) = loop {
        // The source inline middleware chooses a new reference after each placement flip.
        let a = inline.map_or(bounds, |reference| reference.rect(candidate.side));
        let position = if let Some(offsets) = offsets {
            offsets.resolve(
                p,
                OffsetContext {
                    side: p.side.logical_placement(candidate.side, direction),
                    align: candidate.align,
                    anchor: (a.width, a.height).into(),
                    positioner: s.into(),
                },
            )?
        } else {
            p
        };
        let raw = coordinates(a, s, candidate, position, rtl);
        let point = if before {
            fit(a, candidate, position, raw)
        } else {
            raw
        };
        let mut over = overflow(a, s, v, candidate, rtl, flip_pad, point);
        if context_menu {
            // Base disables main-axis flip for a cursor anchor. Alignment can still flip.
            over[0] = 0.0;
        }
        if !point.0.is_finite() || !point.1.is_finite() || over.iter().any(|n| !n.is_finite()) {
            return Err(GeometryError::Overflow);
        }
        if over.iter().all(|n| *n <= 0.0) || resets == 50 {
            break (candidate, position, raw, a);
        }
        let considered = || flip.with_current(candidate, over);
        if let Some(&next) = candidates.get(flip.index + 1)
            && (next.side.vertical() == initial.side.vertical()
                || considered()
                    .all(|(c, o)| c.side.vertical() != initial.side.vertical() || o[0] > 0.0))
        {
            flip.overflows.push((candidate, over));
            flip.index += 1;
            candidate = next;
            resets += 1;
            continue;
        }
        let winner = considered()
            .filter(|(_, o)| o[0] <= 0.0)
            .min_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]))
            .or_else(|| {
                considered()
                    .filter(|(test, _)| {
                        let vertical = test.side.vertical();
                        vertical == initial.side.vertical() || vertical
                    })
                    .min_by(|(_, a), (_, b)| {
                        let sum = |o: &[f64; 3]| o.iter().filter(|n| **n > 0.0).sum::<f64>();
                        sum(a).total_cmp(&sum(b))
                    })
            })
            .map_or(initial, |(candidate, _)| candidate);
        if winner == candidate {
            break (candidate, position, raw, a);
        }
        candidate = winner;
        resets += 1;
    };
    flip.candidate = Some(selected);
    let (mut x, mut y) = fit(a, selected, p, raw);
    // Client boxes can be integer CSS pixels while the measured floating rect stays fractional.
    let vertical = selected.side.vertical();
    let actual_length = if vertical { s.0 } else { s.1 };
    let client = if vertical {
        geometry.client.0
    } else {
        geometry.client.1
    };
    let length = if client == 0.0 { actual_length } else { client };
    let arrow_length = if vertical {
        geometry.size.0
    } else {
        geometry.size.1
    };
    let anchor_length = if vertical { a.width } else { a.height };
    let padding: f64 = if context_menu { 0.0 } else { 5.0 };
    let min_padding = padding.min(length / 2.0 - arrow_length / 2.0 - 1.0);
    let max = length - arrow_length - min_padding;
    let center_at = |x: f64, y: f64| {
        let origin = if vertical {
            a.x + anchor_length / 2.0 - x
        } else {
            a.y + anchor_length / 2.0 - y
        };
        origin - arrow_length / 2.0 + (length - actual_length) / 2.0
    };
    let center = center_at(x, y);
    let mut arrow = clamp(min_padding, center, max);
    if selected.align != Align::Center
        && center != arrow
        && anchor_length / 2.0 - min_padding - arrow_length / 2.0 < 0.0
    {
        let delta = if center < min_padding {
            center - min_padding
        } else {
            center - max
        };
        if vertical {
            x += delta;
        } else {
            y += delta;
        }
        (x, y) = fit(a, selected, p, (x, y));
        arrow = clamp(min_padding, center_at(x, y), max);
    }
    let arrow_center = arrow + arrow_length / 2.0;
    let origin = match selected.side {
        Side::Top => (arrow_center, s.1 + p.side_offset),
        Side::Bottom => (arrow_center, -p.side_offset),
        Side::Left => (s.0 + p.side_offset, arrow_center),
        Side::Right => (-p.side_offset, arrow_center),
        _ => unreachable!(),
    };
    let origin = if context_menu && vertical && (raw.1 - y).abs() > p.side_offset {
        (arrow_center, a.y + a.height / 2.0 - y)
    } else {
        origin
    };
    if ![x, y, origin.0, origin.1].iter().all(|n| n.is_finite()) {
        return Err(GeometryError::Overflow);
    }
    // Floating UI size() uses the unrounded, fitted rectangle. Horizontal placement
    // shifts on Y, and a cursor menu shifts on both axes, so their full clip height is available.
    let clipping_height = v.1 - pad[0] - pad[2];
    let available_height = if context_menu {
        clipping_height
    } else {
        match selected.side {
            Side::Top => clipping_height.min(y + s.1 - pad[0]),
            Side::Bottom => clipping_height.min(v.1 - pad[2] - y),
            _ => clipping_height,
        }
    };
    let clipping_width = v.0 - pad[1] - pad[3];
    let available_width = if context_menu {
        clipping_width
    } else {
        match selected.side {
            Side::Left => clipping_width.min(x + s.0 - pad[3]),
            Side::Right => clipping_width.min(v.0 - pad[1] - x),
            _ => clipping_width,
        }
    };
    Ok(ArrowPlacement {
        offset: arrow,
        reference: a,
        available_width: available_width.max(0.0),
        available_height: available_height.max(0.0),
        placement: Placement {
            x,
            y,
            side: selected.side,
            align: selected.align,
            origin,
            anchor_hidden: if context_menu {
                a.x + a.width < 0.0 || a.y + a.height < 0.0 || a.x > v.0 || a.y > v.1
            } else {
                a.x + a.width <= 0.0
                    || a.y + a.height <= 0.0
                    || a.x >= v.0
                    || a.y >= v.1
                    || (a.width == 0.0 && a.height == 0.0 && a.x == 0.0 && a.y == 0.0)
            },
        },
    })
}
