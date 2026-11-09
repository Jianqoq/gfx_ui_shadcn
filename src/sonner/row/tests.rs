//! Custom content uses the full notice width and the same affine as its native row.
use super::*;
use crate::sonner::{SonnerDuration, SonnerManager, SonnerOptions, ToasterProps, model::Model};
use gfx_ui::{
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    motion::MotionPolicy,
    prelude::*,
    semantics::AutomationSnapshot,
    testing::{settled_semantic_snapshot, with_build_context},
};
struct Fixture {
    _host: Box<Rect>,
    model: Rc<Model>,
    row: Box<SonnerRow>,
}
fn fixture(ctx: &mut BuildContext<'_>, percent: bool) -> Fixture {
    let host = Rect::build(ctx).unwrap();
    let model = Model::new(ctx, host.as_ref()).unwrap();
    let manager = SonnerManager::new();
    model
        .configure(ToasterProps::default(), manager.clone())
        .unwrap();
    model.size((820., 560.));
    manager.custom::<Rect>(
        "Custom notification",
        SonnerOptions {
            duration: Some(SonnerDuration::Persistent),
            ..Default::default()
        },
        move |root, _| {
            if percent {
                root.width(pct(100.));
            } else {
                root.width(px(356.));
            }
            root.height(px(48.)).automation_id("custom-content");
            Ok(())
        },
    );
    let record = model.rows()[0].clone();
    model.measure(&record, 48.);
    let theme = Theme::default();
    theme.motion.set(MotionPolicy::Instant);
    let mut row = SonnerRow::build(ctx).unwrap();
    row.configure(ctx, &theme, &model, &record).unwrap();
    Fixture {
        _host: host,
        model,
        row,
    }
}
fn snapshot(f: &mut Fixture, ctx: &mut BuildContext<'_>) -> AutomationSnapshot {
    for _ in 0..64 {
        let result = settled_semantic_snapshot(f.row.as_mut(), ctx, (820., 560.)).unwrap();
        if f.row.pending.is_none() && f.row.mounted.is_some() {
            return result;
        }
    }
    panic!("native custom content did not commit");
}
#[test]
fn percent_custom_root_fills_the_notice_without_a_fixed_pixel_width() {
    with_build_context(|ctx| {
        let mut f = fixture(ctx, true);
        let tree = snapshot(&mut f, ctx);
        let child = tree.unique_node_by_automation_id("custom-content").unwrap();
        assert!(
            (child.bounds.width - 356.).abs() < 0.01,
            "{:?}",
            child.bounds
        );
        let identity = (f.row.id(), child.id);
        for width in [420., 300., 820.] {
            f.model.size((width, 560.));
            let tree = snapshot(&mut f, ctx);
            let child = tree.unique_node_by_automation_id("custom-content").unwrap();
            let available = f.row.root.get_base().get_size().0;
            assert!(available > 0.);
            assert!(
                (child.bounds.width - available).abs() < 0.01,
                "{:?}/{available}",
                child.bounds
            );
            assert!((f.row.content.get_base().get_size().0 - available).abs() < 0.01);
            assert_eq!((f.row.id(), child.id), identity);
        }
    });
}
#[test]
fn scaled_custom_descendants_keep_the_row_width_and_center() {
    with_build_context(|ctx| {
        let mut f = fixture(ctx, false);
        let before = snapshot(&mut f, ctx);
        let identity = before
            .unique_node_by_automation_id("custom-content")
            .unwrap()
            .id;
        for scale in [0.95, 0.90, 1.0] {
            let affine = Affine::new([
                scale,
                0.,
                0.,
                scale,
                (1. - scale) * 356. * 0.5,
                (1. - scale) * 48. * 0.5,
            ]);
            f.row.root.translate(affine);
            let tree = snapshot(&mut f, ctx);
            let child = tree.unique_node_by_automation_id("custom-content").unwrap();
            let row = f.row.root.get_base().world_bounds();
            assert!(
                (child.bounds.width - row.width() as f32).abs() < 0.01,
                "child={:?}, row={row:?}",
                child.bounds
            );
            assert!(
                (child.bounds.x - row.x0 as f32).abs() < 0.01,
                "child={:?}, row={row:?}",
                child.bounds
            );
            assert!(
                (child.bounds.height - row.height() as f32).abs() < 0.01,
                "child={:?}, row={row:?}",
                child.bounds
            );
            assert_eq!(child.id, identity);
        }
    });
}
