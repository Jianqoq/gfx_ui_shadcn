use super::{
    dynamics::{Drag, DragUpdate, release},
    geometry::{Geometry, Measurement, Slide},
    *,
};
use crate::{test_frames::idle, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    motion::MotionPolicy,
    prelude::*,
    testing::with_build_context,
};
use std::{
    cell::{Cell, RefCell},
    time::{Duration, Instant},
};

fn measurement(width: f64, sizes: &[f64]) -> Measurement {
    with_build_context(|ctx| {
        let mut start = 0.;
        let slides = sizes
            .iter()
            .map(|&size| {
                let id = Rect::build(ctx).unwrap().id();
                let slide = Slide {
                    id,
                    start,
                    size,
                    end_margin: 0.0,
                };
                start += size;
                slide
            })
            .collect();
        Measurement {
            track: width,
            viewport_start: 16.,
            viewport_size: width - 16.,
            slides,
        }
    })
}

#[test]
fn default_measured_snap_positions_and_bounds() {
    let geometry = Geometry::new(
        measurement(336., &[336., 336., 336.]),
        CarouselOptions::default(),
    );
    assert_eq!(geometry.snaps, [0., -336., -672.]);
    assert_eq!(geometry.index(-1), 0);
    assert_eq!(geometry.index(9), 2);
    // IntersectionObserver includes a slide that exactly touches the clipped viewport edge.
    assert_eq!(geometry.slides_in_view(-336., 0.), [1, 2]);
    assert_eq!(geometry.slides_in_view(-336., 0.25), [1]);
}

#[test]
fn insufficient_loop_falls_back_to_contained_snaps() {
    let options = CarouselOptions {
        loop_slides: true,
        ..Default::default()
    };
    let short = Geometry::new(measurement(336., &[112., 112.]), options);
    assert!(!short.looping);
    assert_eq!(short.snaps, [0.]);
    let long = Geometry::new(measurement(336., &[336., 336., 336.]), options);
    assert!(long.looping);
    assert_eq!(long.index(-1), 2);
    assert_eq!(long.target(2, 0.0, 1), 336.0);
    assert_eq!(long.target(0, -672.0, -1), -1008.0);
}

#[test]
fn automatic_groups_clip_the_final_partial_group() {
    let geometry = Geometry::new(
        measurement(336., &[168.; 5]),
        CarouselOptions {
            align: CarouselAlignment::Start,
            slides_to_scroll: CarouselGroup::Auto,
            ..Default::default()
        },
    );
    assert_eq!(geometry.snaps, [0., -336., -504.]);
    assert_eq!(geometry.groups, [0..2, 2..4, 4..5]);
    assert_eq!(geometry.nearest(-432.), 2);
    assert_eq!(geometry.slides_in_view(-504., 0.25), [3, 4]);
}

#[test]
fn mouse_flick_expires_and_edge_resistance_uses_magnitude() {
    let options = CarouselOptions::default();
    let geometry = Geometry::new(measurement(336., &[336.; 3]), options);
    let start = Instant::now();
    let mut drag = Drag::new((150., 30.), 0., start, false);
    assert_eq!(
        drag.update((30., 180.), 1., start + Duration::from_millis(80)),
        DragUpdate::Moved
    );
    assert!(drag.moved(options.drag_threshold));
    assert_eq!(
        drag.force(start + Duration::from_millis(100), options, 1.),
        -360.
    );
    assert_eq!(
        drag.force(start + Duration::from_millis(260), options, 1.),
        0.
    );
    let (index, response) = release(&geometry, options, 0, 100., 300.);
    assert_eq!(index, 0);
    assert_eq!(response.target, 0.);
    assert!((response.duration - (25. - 10. * 2. / 3.)).abs() < 1e-12);
}

#[test]
fn touch_admits_the_first_main_axis_motion_and_keeps_the_axis() {
    let start = Instant::now();
    let mut drag = Drag::new((150., 20.), 0., start, true);
    assert_eq!(
        drag.update((150., 20.), 1., start + Duration::from_millis(5)),
        DragUpdate::StationaryTouch
    );
    assert_eq!(
        drag.update((145., 25.), 1., start + Duration::from_millis(10)),
        DragUpdate::CrossAxisTouch
    );
    assert_eq!(drag.target, 0.);
    assert!(!drag.moved(0.));

    let mut drag = Drag::new((150., 20.), 0., start, true);
    assert_eq!(
        drag.update((140., 25.), 1., start + Duration::from_millis(10)),
        DragUpdate::Moved
    );
    assert_eq!(
        drag.update((50., 220.), 1., start + Duration::from_millis(80)),
        DragUpdate::Moved
    );
    assert_eq!(drag.target, -100.);
    let release_time = start + Duration::from_millis(100);
    let options = CarouselOptions::default();
    assert_eq!(drag.force(release_time, options, 1.), -400.);
    let free = CarouselOptions {
        drag_free: true,
        ..options
    };
    assert_eq!(drag.force(release_time, free, 1.), -600.);
    assert_eq!(drag.force(release_time, options, -1.), 400.);
    assert_eq!(drag.force(start + Duration::from_millis(251), free, 1.), 0.);
}

fn append_content(
    root: &Carousel,
    configure: impl Fn(&mut CarouselContent, &mut BuildContext) -> anyhow::Result<()> + 'static,
) {
    let api = root.api();
    root.root
        .handle()
        .push_with::<CarouselContent, _>(move |content, ctx| {
            content.configure(ctx, &api, 16.)?;
            configure(content, ctx).map_err(Into::into)
        })
        .unwrap();
}

#[test]
fn nested_slide_commit_preserves_start_index_and_reports_one_init() {
    with_build_context(|ctx| {
        let mut carousel = Carousel::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = CarouselState::new(
            CarouselOrientation::Horizontal,
            CarouselOptions {
                start_index: 2,
                ..Default::default()
            },
        );
        let api_snap = Rc::new(Cell::new(None));
        let events = Rc::new(RefCell::new(Vec::new()));
        carousel
            .configure(
                ctx,
                &theme,
                &state,
                CarouselProps::default(),
                CarouselEvents {
                    on_api: Some({
                        let api_snap = api_snap.clone();
                        Rc::new(move |api| {
                            api_snap.set(Some(api.snapshot()?.selected));
                            Ok(())
                        })
                    }),
                    on_event: Some({
                        let events = events.clone();
                        Rc::new(move |_, event| {
                            events.borrow_mut().push(event);
                            Ok(())
                        })
                    }),
                },
            )
            .unwrap();
        carousel.root.width(px(320.));
        let api = carousel.api();
        let parent = api.clone();
        append_content(&carousel, move |content, _| {
            content.inner.root.height(px(160.));
            let track = content.inner.track.handle();
            for _ in 0..3 {
                let api = parent.clone();
                track.push_with::<CarouselItem, _>(move |item, ctx| {
                    item.configure(ctx, &api, CarouselItemProps::default())?;
                    Ok(())
                })?;
            }
            Ok(())
        });
        idle(carousel.as_mut(), ctx, (560., 470.)).unwrap();
        assert_eq!(api_snap.get(), Some(2));
        assert_eq!(api.nodes().unwrap().slides.len(), 3);
        assert_eq!(api.snapshot().unwrap().offset, -672.);
        let init_events = events
            .borrow()
            .iter()
            .copied()
            .filter(|event| {
                matches!(
                    event,
                    CarouselEvent::Init | CarouselEvent::ReInit | CarouselEvent::SlidesChanged
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(init_events, [CarouselEvent::Init]);

        assert!(api.scroll_previous(true).unwrap());
        let before = api.snapshot().unwrap();
        assert_eq!(
            (before.selected, before.previous, before.offset),
            (1, 2, -336.)
        );
        carousel.root.width(px(264.));
        idle(carousel.as_mut(), ctx, (560., 470.)).unwrap();
        let resized = api.snapshot().unwrap();
        assert_eq!(
            (resized.selected, resized.previous, resized.offset),
            (1, 1, -280.)
        );
        assert!(
            events
                .borrow()
                .ends_with(&[CarouselEvent::ReInit, CarouselEvent::Resize])
        );
    });
}

struct CountingPlugin(Rc<Cell<u32>>, Rc<Cell<u32>>);
impl CarouselPlugin for CountingPlugin {
    fn mount(&self, _api: &CarouselApi) -> anyhow::Result<Box<dyn FnOnce()>> {
        self.0.set(self.0.get() + 1);
        let cleanups = self.1.clone();
        Ok(Box::new(move || cleanups.set(cleanups.get() + 1)))
    }
}

#[test]
fn reinit_and_destroy_retire_plugin_and_subscription_lifetimes() {
    with_build_context(|ctx| {
        let mut carousel = Carousel::build(ctx).unwrap();
        let mounts = Rc::new(Cell::new(0));
        let cleanups = Rc::new(Cell::new(0));
        carousel
            .configure(
                ctx,
                &Theme::default(),
                &CarouselState::default(),
                CarouselProps {
                    plugins: vec![Rc::new(CountingPlugin(mounts.clone(), cleanups.clone()))],
                    ..Default::default()
                },
                CarouselEvents::default(),
            )
            .unwrap();
        carousel.root.width(px(320.));
        let api = carousel.api();
        append_content(&carousel, |content, _| {
            content.inner.root.height(px(160.));
            Ok(())
        });
        let seen = Rc::new(Cell::new(0));
        let listener = seen.clone();
        let subscription = api
            .on(
                CarouselEvent::ReInit,
                Rc::new(move |_, _| {
                    listener.set(listener.get() + 1);
                    Ok(())
                }),
            )
            .unwrap();
        idle(carousel.as_mut(), ctx, (560., 470.)).unwrap();
        api.re_init().unwrap();
        idle(carousel.as_mut(), ctx, (560., 470.)).unwrap();
        assert_eq!((mounts.get(), cleanups.get(), seen.get()), (2, 1, 1));
        drop(subscription);
        api.re_init().unwrap();
        idle(carousel.as_mut(), ctx, (560., 470.)).unwrap();
        assert_eq!((mounts.get(), cleanups.get(), seen.get()), (3, 2, 1));
        api.destroy().unwrap();
        api.destroy().unwrap();
        assert_eq!(cleanups.get(), 3);
        assert!(api.scroll_to(0, true).is_err());
    });
}
