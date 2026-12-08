//! Opt-in Release timing of committed native viewport geometry with a visibility subscriber.
use super::*;
use gfx_ui::{
    build::SceneInfo,
    hit_test::result::BoxHitTestResult,
    interaction::spatial_index::ClipRegion,
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::time::{Duration, Instant};

#[derive(WidgetTrace)]
struct TimedViewport {
    #[widget_trace]
    inner: Box<MessageScrollerViewport>,
    samples: Vec<Duration>,
}

fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<TimedViewport>> {
    Ok(Box::new(TimedViewport {
        inner: MessageScrollerViewport::build(ctx)?,
        samples: Vec::with_capacity(128),
    }))
}

fn prepare(
    v: &mut TimedViewport,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.inner.before_compute_layout(ctx, visible)
}

fn layout(v: &mut TimedViewport, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<SceneInfo> {
    let before = Instant::now();
    let info = v.inner.after_compute_layout(ctx)?;
    v.samples.push(before.elapsed());
    Ok(info)
}

fn hit(
    v: &TimedViewport,
    result: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(result, point, clip)
}

native_alias!([] TimedViewport => MessageScrollerViewport,build:build,before:prepare,hit:hit,scene:layout);

#[component(hierarchy:root {viewport})]
struct Transcript {
    #[child]
    root: Rect,
    #[child]
    viewport: TimedViewport,
}

#[test]
#[ignore = "Release timing varies by machine; run explicitly"]
fn steady_scroll_stays_sub_frame_with_two_thousand_native_rows() {
    with_build_context(|ctx| {
        for count in [100, 500, 1_000, 2_000] {
            let mut scene = Transcript::build(ctx).unwrap();
            let size = (520., 240.);
            scene.root.width(px(size.0)).height(px(size.1));
            let provider = MessageScrollerProvider::new(
                ctx,
                scene.root.as_ref(),
                Options {
                    opening: Opening::Start,
                    ..Default::default()
                },
            )
            .unwrap();
            let viewport = &mut scene.viewport.inner;
            viewport.apply(ctx, &Theme::default(), &provider).unwrap();
            let content = viewport.content_mut();
            content.apply(ctx, &provider).unwrap();
            for index in 0..count {
                let provider = provider.clone();
                content
                    .root
                    .handle()
                    .push_with::<crate::message_scroller::MessageScrollerItem, _>(
                        move |item, ctx| {
                            item.apply(
                                ctx,
                                &provider,
                                crate::message_scroller::MessageScrollerItemProps {
                                    message_id: Some(format!("m{index}")),
                                    scroll_anchor: index % 2 == 0,
                                },
                            )?;
                            item.root.height(px(56.));
                            Ok(())
                        },
                    )
                    .unwrap();
            }
            let visibility = provider.visibility().unwrap();
            settled_semantic_snapshot(scene.as_mut(), ctx, size).unwrap();
            let rail = scene.viewport.inner.inner.rail.controller();
            let maximum = rail.max_offset();
            assert!(maximum > 0.);
            let mut samples = Vec::with_capacity(64);
            for step in 0..66 {
                let position = maximum * (step + 1) as f32 / 67.;
                rail.set_offset(position).unwrap();
                scene.viewport.samples.clear();
                settled_semantic_snapshot(scene.as_mut(), ctx, size).unwrap();
                assert!(!scene.viewport.samples.is_empty());
                assert!((scene.viewport.inner.position() - position).abs() < 0.001);
                if step >= 2 {
                    samples.push(scene.viewport.samples.iter().copied().sum::<Duration>());
                }
            }
            assert!(
                !visibility
                    .snapshot()
                    .unwrap()
                    .visible_message_ids
                    .is_empty()
            );
            samples.sort_unstable();
            let median = samples[samples.len() / 2];
            let p95 = samples[(samples.len() * 95 / 100).min(samples.len() - 1)];
            println!(
                "{count} rows, {} scroll commits, median {:.3} ms, p95 {:.3} ms",
                samples.len(),
                median.as_secs_f64() * 1000.,
                p95.as_secs_f64() * 1000.
            );
            assert!(
                median < Duration::from_millis(16),
                "{count} rows exceeded the frame budget"
            );
            scene.drop_widget(ctx).unwrap();
        }
    });
}
