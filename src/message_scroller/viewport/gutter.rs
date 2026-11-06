//! Resolve horizontal overflow against an ordinary Taffy layout before reserving its gutter.
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::taffy::{Layout, Overflow, Size},
    scene::scene_ctx::SceneCtx,
};

#[derive(Default)]
pub(super) enum HorizontalGutter {
    #[default]
    Unreserved,
    Reserving,
    Reserved {
        extent: Size<f32>,
        topology: u64,
    },
}

impl HorizontalGutter {
    pub(super) fn prepare(
        &mut self,
        root: &mut Rect,
        ctx: &mut BuildContext,
        parent_visible: bool,
    ) -> gfx_ui::errors::Result<()> {
        if matches!(self, Self::Reserved { .. }) && ctx.tree.is_dirty(root.id())? {
            // Measure a new authored layout without the horizontal bar first. The previous bar
            // can change percentage-height children and their widths, biasing an overflow test.
            self.reset(root);
            root.before_compute_layout(ctx, parent_visible)?;
        }
        Ok(())
    }

    /// False means the current overflow and offsets are provisional until the requested layout.
    pub(super) fn resolve(&mut self, root: &mut Rect, layout: Layout, ctx: &mut SceneCtx) -> bool {
        let topology = ctx.tree.structure_generation();
        match *self {
            Self::Unreserved if layout.scroll_width() > 0. => {
                root.overflow_x(Overflow::Scroll);
                *self = Self::Reserving;
            }
            Self::Reserving => {
                // Keep the no-gutter decision even if reserving height changed the width.
                *self = Self::Reserved {
                    extent: layout.size,
                    topology,
                };
                return true;
            }
            Self::Reserved {
                extent,
                topology: previous,
            } if extent != layout.size || previous != topology => {
                // Parent constraints and deferred child adoption may change after prepare.
                self.reset(root);
            }
            _ => return true,
        }
        ctx.request_redraw();
        false
    }

    fn reset(&mut self, root: &mut Rect) {
        root.overflow_x(Overflow::Hidden);
        *self = Self::Unreserved;
    }
}
