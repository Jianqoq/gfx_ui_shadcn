//! Drive actual queued native child commits to quiescence, separately from one-frame layout retries.
use gfx_ui::{
    build::{BuildContext, Widget},
    semantics::AutomationSnapshot,
    testing::settled_semantic_snapshot,
};
pub fn idle<W: Widget>(
    widget: &mut W,
    ctx: &mut BuildContext,
    size: (f32, f32),
) -> anyhow::Result<AutomationSnapshot> {
    let redraw = widget.get_base().get_redraw_signal();
    for _ in 0..64 {
        let topology = ctx.tree.structure_generation();
        redraw.set(false);
        let snapshot = settled_semantic_snapshot(widget, ctx, size)?;
        if topology == ctx.tree.structure_generation() && !redraw.get() {
            return Ok(snapshot);
        }
    }
    Err(anyhow::anyhow!(
        "native child commits did not reach quiescence"
    ))
}
