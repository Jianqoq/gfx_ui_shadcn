//! A user renderer may synchronously update the controlled source; borrow guards must not escape.
#[path = "support/context.rs"]
mod fonts;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, macros::component, var::StateCell},
    progress::{Progress, ProgressProps, ProgressValue, ProgressValueProps},
    theme::Theme,
};
#[component(hierarchy:root {value})]
struct Case {
    #[child]
    root: Progress,
    #[child]
    value: ProgressValue,
}
#[test]
fn a_reentrant_value_formatter_observes_and_presents_the_latest_controlled_reading() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let source = StateCell::new(Some(1.));
        let mut case = Case::build(ctx).unwrap();
        case.root
            .configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        let newer = source.clone();
        case.value
            .configure(
                ctx,
                &theme,
                ProgressValueProps {
                    formatter: Some(std::rc::Rc::new(move |display| {
                        if display.reading.value == Some(1.) {
                            newer.set(Some(2.));
                        }
                        format!("value {}", display.formatted_value)
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(case.as_mut(), ctx, (300., 100.)).unwrap();
        assert_eq!(source.get_val(), Some(2.));
        assert_eq!(case.value.text.get_buffer().lines[0].text(), "value 2%");
        source.set(Some(1.));
        frames::idle(case.as_mut(), ctx, (300., 100.)).unwrap();
        assert_eq!(source.get_val(), Some(2.));
        assert_eq!(case.value.text.get_buffer().lines[0].text(), "value 2%");
    });
}

#[test]
fn retained_value_renderers_release_caller_captures_on_window_teardown() {
    let input = StateCell::new(Some(40.));
    let count = std::rc::Rc::new(std::cell::Cell::new(0));
    let resource = std::rc::Rc::new(());
    let weak = std::rc::Rc::downgrade(&resource);
    let (case, redraw) = fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let mut case = Case::build(ctx).unwrap();
        case.root
            .configure(ctx, &theme, &input, ProgressProps::default())
            .unwrap();
        let guard = resource.clone();
        let calls = count.clone();
        case.value
            .configure(
                ctx,
                &theme,
                ProgressValueProps {
                    formatter: Some(std::rc::Rc::new(move |display| {
                        let _keep = &guard;
                        calls.set(calls.get() + 1);
                        display.formatted_value.clone()
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(case.as_mut(), ctx, (300., 100.)).unwrap();
        let redraw = case.get_base().get_redraw_signal();
        (case, redraw)
    });
    drop(resource);
    assert!(
        weak.upgrade().is_none(),
        "the retained widget kept the caller's renderer after its window closed"
    );
    let before = count.get();
    redraw.set(false);
    input.set(Some(80.));
    assert_eq!(count.get(), before);
    assert!(!redraw.get());
    assert_eq!(case.value.text.get_buffer().lines[0].text(), "40%");
}

#[test]
fn a_dynamic_value_renderer_never_observes_a_fake_indeterminate_parent_before_mount() {
    for (input, expected) in [(Some(40.), "40%"), (None, "indeterminate")] {
        fonts::with_fonts(|ctx| {
            let theme = Theme::default();
            let mut root = Progress::build(ctx).unwrap();
            root.configure(
                ctx,
                &theme,
                &StateCell::new(input),
                ProgressProps::default(),
            )
            .unwrap();
            let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let observed = calls.clone();
            root.root
                .handle()
                .push_with::<ProgressValue, _>(move |value, ctx| {
                    let observed = observed.clone();
                    let before = observed.clone();
                    value.configure(
                        ctx,
                        &theme,
                        ProgressValueProps {
                            formatter: Some(std::rc::Rc::new(move |display| {
                                observed
                                    .borrow_mut()
                                    .push(display.value_argument().to_owned());
                                display.formatted_value.clone()
                            })),
                            ..Default::default()
                        },
                    )?;
                    assert!(
                        before.borrow().is_empty(),
                        "caller code ran inside an unpublished factory without a real parent"
                    );
                    Ok(())
                })
                .unwrap();
            frames::idle(root.as_mut(), ctx, (300., 100.)).unwrap();
            assert_eq!(
                *calls.borrow(),
                [expected],
                "configuration must wait for the real Progress context, including a genuine null root"
            );
        });
    }
}
