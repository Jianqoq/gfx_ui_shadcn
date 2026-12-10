use super::{Entry, Rails, index};
use crate::{
    direction::Direction,
    scroll_area::{ScrollAreaSnapshot, ScrollOrientation, geometry::BarGeometry},
};
use gfx_ui::{ids::ElementId, layout::LayoutTree, lib::peniko::kurbo::Affine, var::StateCell};
use std::rc::Rc;

pub(in crate::scroll_area) struct Parts {
    pub root: ElementId,
    pub thumb: ElementId,
    pub motion: StateCell<Affine>,
}

pub(in crate::scroll_area) struct Layout {
    pub size: (f32, f32),
    pub padding: f32,
    pub margin: f32,
}

impl Layout {
    pub fn read(
        tree: &LayoutTree,
        root: ElementId,
        thumb: ElementId,
        axis: ScrollOrientation,
        thin: bool,
    ) -> gfx_ui::errors::Result<Self> {
        let rail = tree.layout(root)?;
        let thumb = tree.node(thumb)?;
        let (padding, margin) = if axis == ScrollOrientation::Horizontal {
            let margin = thumb.layout().margin;
            // The source doubles margin-inline-start in horizontal orientation for Safari.
            let inline_start = if thumb.style().direction.is_rtl() {
                margin.right
            } else {
                margin.left
            };
            (rail.padding.left + rail.padding.right, inline_start * 2.)
        } else {
            let margin = thumb.layout().margin;
            (
                rail.padding.top + rail.padding.bottom,
                margin.top + margin.bottom,
            )
        };
        // The stock parts read CSSOM offsetWidth/Height. Thin native rails use layout extents.
        let size = if thin {
            (rail.size.width, rail.size.height)
        } else {
            (rail.size.width.round(), rail.size.height.round())
        };
        Ok(Self {
            size,
            padding,
            margin,
        })
    }

    pub fn span(&self, axis: ScrollOrientation) -> f32 {
        if axis == ScrollOrientation::Horizontal {
            self.size.0
        } else {
            self.size.1
        }
    }
}

impl Rails {
    pub fn request_measurement(&self) {
        self.measurement_pending.set(true);
    }

    pub fn measure(
        &self,
        tree: &LayoutTree,
        snapshot: ScrollAreaSnapshot,
        behavior: Direction,
        live: bool,
    ) -> gfx_ui::errors::Result<bool> {
        if !live && !self.measurement_pending.get() {
            return Ok(false);
        }
        let metrics = snapshot.source_metrics();
        if metrics.content.0 == 0. || metrics.content.1 == 0. {
            return Ok(false);
        }
        let horizontal = self.projected(tree, ScrollOrientation::Horizontal)?;
        let vertical = self.projected(tree, ScrollOrientation::Vertical)?;
        let (x, y) = metrics.has_overflow();
        let corner = if x && y {
            (
                vertical.as_ref().map_or(0., |(_, layout)| layout.size.0),
                horizontal.as_ref().map_or(0., |(_, layout)| layout.size.1),
            )
        } else {
            (0., 0.)
        };
        // Read both tracks from the same layout. The first source measurement reserves
        // the new corner in its length calculation before layout has used those insets.
        let previous = self.corner.get_val();
        let reserved = if previous == (0., 0.) && !live {
            corner
        } else {
            (0., 0.)
        };
        let mut lengths = self.thumb_size.get_val();
        let mut poses = [None, None];
        for (axis, part, viewport, content, offset, reserve) in [
            (
                ScrollOrientation::Horizontal,
                horizontal,
                metrics.viewport.0,
                metrics.content.0,
                metrics.scroll_left(),
                reserved.0,
            ),
            (
                ScrollOrientation::Vertical,
                vertical,
                metrics.viewport.1,
                metrics.content.1,
                metrics.offset.1,
                reserved.1,
            ),
        ] {
            let Some((entry, layout)) = part else {
                let length = BarGeometry::calculate(viewport, content, viewport, 0., 0.)?.length;
                if index(axis) == 0 {
                    lengths.0 = length;
                } else {
                    lengths.1 = length;
                }
                continue;
            };
            if entry.thin.get() {
                continue;
            }
            let span = layout.span(axis);
            let mut geometry = BarGeometry::calculate(
                viewport,
                content,
                (span - reserve).max(0.),
                layout.padding,
                layout.margin,
            )?;
            // Pointer travel and the thumb transform use the full measured rail span.
            geometry.span = span;
            let horizontal = axis == ScrollOrientation::Horizontal;
            let position =
                f64::from(geometry.visual_offset(offset, horizontal && behavior == Direction::Rtl));
            let translation = if horizontal {
                lengths.0 = geometry.length;
                Affine::translate((position, 0.))
            } else {
                lengths.1 = geometry.length;
                Affine::translate((0., position))
            };
            poses[index(axis)] = Some((entry, translation));
        }
        self.measurement_pending.set(false);
        let mut changed = self.thumb_size.get_val() != lengths || previous != corner;
        for (entry, translation) in poses.into_iter().flatten() {
            changed |= entry.parts.motion.get_val() != translation;
            entry.parts.motion.set_if_changed(translation);
        }
        self.thumb_size.set_if_changed(lengths);
        self.corner.set_if_changed(corner);
        Ok(changed)
    }

    fn projected(
        &self,
        tree: &LayoutTree,
        axis: ScrollOrientation,
    ) -> gfx_ui::errors::Result<Option<(Rc<Entry>, Layout)>> {
        let Some(entry) = self.current(axis) else {
            return Ok(None);
        };
        let layout = Layout::read(
            tree,
            entry.parts.root,
            entry.parts.thumb,
            axis,
            entry.thin.get(),
        )?;
        Ok(Some((entry, layout)))
    }
}
