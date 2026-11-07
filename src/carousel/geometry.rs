//! Embla's layout rules consume native untransformed slide rectangles.
use super::{CarouselContain, CarouselGroup, CarouselOptions};
use gfx_ui::ids::ElementId;
use std::ops::Range;

const PIXEL_TOLERANCE: f64 = 2.0;
const LOOP_GUARD: f64 = 0.1;
const SLIDE_ROUNDING: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slide {
    pub id: ElementId,
    pub start: f64,
    pub size: f64,
    pub end_margin: f64,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub(super) struct Measurement {
    pub track: f64,
    pub viewport_start: f64,
    pub viewport_size: f64,
    pub slides: Vec<Slide>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct LoopPoint {
    slide: usize,
    pivot: f64,
    greater: f64,
    smaller: f64,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Geometry {
    pub measurement: Measurement,
    pub snaps: Vec<f64>,
    pub groups: Vec<Range<usize>>,
    pub content_size: f64,
    pub looping: bool,
    pub min: f64,
    pub max: f64,
    loop_points: Vec<LoopPoint>,
}
impl Geometry {
    pub fn new(measurement: Measurement, options: CarouselOptions) -> Self {
        if measurement.slides.is_empty() || measurement.track <= 0.0 {
            return Self {
                measurement,
                ..Default::default()
            };
        }
        let mut result = Self::build(&measurement, options, options.loop_slides);
        if options.loop_slides && !result.can_loop() {
            result = Self::build(&measurement, options, false);
        }
        result.measurement = measurement;
        result
    }

    fn build(m: &Measurement, o: CarouselOptions, looping: bool) -> Self {
        let first = m.slides[0];
        let last = *m.slides.last().unwrap();
        let read_edges = looping || o.contain != CarouselContain::None;
        let start_gap = if read_edges { first.start.abs() } else { 0.0 };
        let end_gap = if read_edges { last.end_margin } else { 0.0 };
        let sizes = m
            .slides
            .iter()
            .enumerate()
            .map(|(i, slide)| {
                if i == 0 {
                    slide.size + start_gap
                } else if let Some(next) = m.slides.get(i + 1) {
                    (next.start - slide.start).abs()
                } else {
                    (slide.size + end_gap).abs()
                }
            })
            .collect::<Vec<_>>();
        let content_size = last.start.abs() + sizes.last().unwrap();
        let mut groups = groups(m, o.slides_to_scroll, looping, start_gap, end_gap);
        let mut snaps = groups
            .iter()
            .map(|range| {
                let first = m.slides[range.start];
                let last = m.slides[range.end - 1];
                let size = (last.start + last.size - first.start).abs();
                -first.start.abs() + o.align.offset(m.track - size)
            })
            .collect::<Vec<_>>();
        let loop_points = if looping && content_size > 0.0 {
            loop_points(m, &sizes, content_size, snaps[0])
        } else {
            Vec::new()
        };
        if !looping && o.contain != CarouselContain::None {
            contain(m, o.contain, content_size, &mut snaps, &mut groups);
        }
        let max = snaps[0];
        let min = if looping {
            max - content_size
        } else {
            *snaps.last().unwrap()
        };
        Self {
            measurement: Measurement::default(),
            snaps,
            groups,
            content_size,
            looping,
            min,
            max,
            loop_points,
        }
    }

    fn can_loop(&self) -> bool {
        // Build stores the same other-slide capacity in every point's test below.
        self.content_size > 0.0 && self.loop_points.iter().all(|point| point.pivot.is_finite())
    }

    pub fn index(&self, index: isize) -> usize {
        let count = self.snaps.len();
        if count == 0 {
            0
        } else if self.looping {
            index.rem_euclid(count as isize) as usize
        } else {
            index.clamp(0, count as isize - 1) as usize
        }
    }
    pub fn position(&self, index: usize) -> f64 {
        self.snaps.get(index).copied().unwrap_or(0.0)
    }
    pub fn constrain(&self, value: f64) -> f64 {
        value.clamp(self.min.min(self.max), self.max.max(self.min))
    }
    pub fn wrap(&self, value: f64) -> f64 {
        if !self.looping || (self.min + LOOP_GUARD..=self.max + LOOP_GUARD).contains(&value) {
            value
        } else {
            let lower = self.min + LOOP_GUARD;
            lower + (value - lower).rem_euclid(self.content_size)
        }
    }
    pub fn target(&self, index: usize, relative_to: f64, direction: i8) -> f64 {
        let snap = self.position(index);
        if !self.looping {
            return snap;
        }
        let period = self.content_size;
        let turns = (relative_to - snap) / period;
        let nearest = snap + turns.round_ties_even() * period;
        if direction < 0 && nearest >= relative_to {
            nearest - period
        } else if direction > 0 && nearest <= relative_to {
            nearest + period
        } else {
            nearest
        }
    }
    pub fn nearest(&self, position: f64) -> usize {
        let position = if self.looping {
            position
        } else {
            self.constrain(position)
        };
        (0..self.snaps.len())
            .min_by(|&a, &b| {
                (self.target(a, position, 0) - position)
                    .abs()
                    .total_cmp(&(self.target(b, position, 0) - position).abs())
            })
            .unwrap_or(0)
    }
    pub fn progress(&self, value: f64) -> f64 {
        let length = self.max - self.min;
        if length == 0.0 {
            0.0
        } else {
            (self.max - self.wrap(value)) / length
        }
    }
    pub fn offsets(&self, wrapped: f64) -> impl Iterator<Item = (usize, f64)> + '_ {
        self.loop_points.iter().map(move |point| {
            (
                point.slide,
                if wrapped > point.pivot {
                    point.greater
                } else {
                    point.smaller
                },
            )
        })
    }
    pub fn slides_in_view(&self, position: f64, threshold: f64) -> Vec<usize> {
        let position = self.wrap(position);
        let m = &self.measurement;
        let end = m.viewport_start + m.viewport_size;
        m.slides
            .iter()
            .enumerate()
            .filter_map(|(i, slide)| {
                let offset = self
                    .offsets(position)
                    .find_map(|(index, value)| (index == i).then_some(value))
                    .unwrap_or(0.0);
                let start = slide.start + position + offset;
                let intersection = end.min(start + slide.size) - m.viewport_start.max(start);
                (intersection >= slide.size * threshold).then_some(i)
            })
            .collect()
    }
}

fn groups(
    m: &Measurement,
    grouping: CarouselGroup,
    looping: bool,
    start_gap: f64,
    end_gap: f64,
) -> Vec<Range<usize>> {
    let count = m.slides.len();
    if let CarouselGroup::Count(size) = grouping {
        return (0..count)
            .step_by(size)
            .map(|i| i..i.saturating_add(size).min(count))
            .collect();
    }
    let mut groups = Vec::new();
    let mut first = 0;
    for last in 1..count {
        let slide = m.slides[last];
        let chunk = slide.start + slide.size - m.slides[first].start
            + if !looping && first == 0 {
                start_gap
            } else {
                0.0
            }
            + if !looping && last + 1 == count {
                end_gap
            } else {
                0.0
            };
        if chunk.abs() > m.track + PIXEL_TOLERANCE {
            groups.push(first..last);
            first = last;
        }
    }
    groups.push(first..count);
    groups
}

fn contain(
    m: &Measurement,
    policy: CarouselContain,
    content: f64,
    snaps: &mut Vec<f64>,
    groups: &mut Vec<Range<usize>>,
) {
    if content <= m.track + PIXEL_TOLERANCE {
        snaps.clear();
        snaps.push(0.0);
        groups.clear();
        groups.push(0..m.slides.len());
        return;
    }
    let end = m.track - content;
    let count = snaps.len();
    for (i, snap) in snaps.iter_mut().enumerate() {
        *snap = if i == 0 || snap.abs() <= 1.0 {
            0.0
        } else if i + 1 == count || (*snap - end).abs() <= 1.0 {
            end
        } else {
            snap.clamp(end, 0.0)
        };
        *snap = (*snap * 1000.0).round() / 1000.0;
    }
    // A single oversized group keeps its leading contained snap.
    if count == 1 {
        groups[0] = 0..m.slides.len();
        return;
    }
    if policy == CarouselContain::KeepSnaps {
        return;
    }
    let first = snaps.iter().rposition(|snap| *snap == snaps[0]).unwrap();
    let last = snaps
        .iter()
        .position(|snap| *snap == snaps[count - 1])
        .unwrap();
    let start = first.min(last);
    snaps.drain(last + 1..);
    snaps.drain(..start);
    groups.drain(last + 1..);
    groups.drain(..start);
    groups[0].start = 0;
    groups.last_mut().unwrap().end = m.slides.len();
}

fn loop_points(m: &Measurement, sizes: &[f64], content: f64, start: f64) -> Vec<LoopPoint> {
    let mut points = Vec::new();
    let capacity: f64 = sizes.iter().sum();
    let mut add = |gap: f64, start_edge: bool, order: &mut dyn Iterator<Item = usize>| {
        let mut remaining = gap;
        for i in order {
            if remaining <= 0.0 {
                break;
            }
            remaining -= sizes[i];
            let slide = m.slides[i];
            let pivot = if capacity - sizes[i] < m.track - LOOP_GUARD {
                f64::NAN
            } else if start_edge {
                -slide.start.abs() - slide.size + SLIDE_ROUNDING + content
            } else {
                -slide.start.abs() + m.track - SLIDE_ROUNDING - content
            };
            let (greater, smaller) = if start_edge {
                (-content, 0.0)
            } else {
                (0.0, content)
            };
            points.push(LoopPoint {
                slide: i,
                pivot,
                greater,
                smaller,
            });
        }
    };
    add(start, true, &mut (0..sizes.len()).rev());
    add(m.track - start - 1.0, false, &mut (0..sizes.len()));
    points
}
