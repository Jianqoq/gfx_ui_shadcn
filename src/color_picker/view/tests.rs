use super::*;
use crate::theme::Mode;
use gfx_ui::{
    semantics::{AutomationValue, SemanticRole},
    testing::{semantic_snapshot, with_build_context},
};
#[component(hierarchy:root {picker})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    picker: ColorPicker,
}
fn host(ctx: &mut BuildContext, state: &ColorPickerState, theme: &Theme) -> Box<Host> {
    let mut host = Host::build(ctx).unwrap();
    host.root
        .width(px(500.))
        .height(px(400.))
        .pad(px(20.))
        .align_items(align_start());
    host.picker
        .configure(ctx, theme, state, Default::default(), Default::default())
        .unwrap();
    host.picker.width(px(338.));
    host.picker.area.height(px(180.));
    host
}
fn idle(host: &mut Host, ctx: &mut BuildContext) {
    crate::test_frames::idle(host, ctx, (500., 400.)).unwrap();
}
#[test]
fn source_reset_synchronizes_all_native_control_sources_before_the_next_frame() {
    with_build_context(|ctx| {
        let state = ColorPickerState::new(Color::WHITE);
        let mut host = host(ctx, &state, &Theme::default());
        idle(host.as_mut(), ctx);
        let current = host.picker.context();
        current.set_hex("#incomplete").unwrap();
        idle(host.as_mut(), ctx);
        state.value.set(Color {
            r: 1,
            g: 35,
            b: 171,
            a: 128,
        });
        let snapshot = current.snapshot().unwrap();
        // Native input can receive another key in this same event transaction.
        // It must edit the replacement source, not a stale previous-frame string.
        assert_eq!(
            &*host.picker.hex_state.value.get_ref(),
            snapshot.hex.as_str()
        );
        assert_eq!(
            host.picker.hue_state.value(),
            Some(SliderValue::Array(vec![snapshot.hue]))
        );
        assert_eq!(
            host.picker.alpha_state.value(),
            Some(SliderValue::Array(vec![128.]))
        );
        current.set_hex("#partial").unwrap();
        idle(host.as_mut(), ctx);
        state.value.set(state.value.get_val());
        assert_eq!(&*host.picker.hex_state.value.get_ref(), "#0123AB80");
        idle(host.as_mut(), ctx);
    });
}
#[test]
fn composed_native_editor_exposes_exactly_four_ranges_and_one_hex_input_and_quiesces() {
    with_build_context(|ctx| {
        for mode in [Mode::Light, Mode::Dark] {
            let theme = Theme::new(mode, Style::Nova);
            let state = ColorPickerState::new(Color {
                r: 24,
                g: 96,
                b: 192,
                a: 128,
            });
            let mut host = host(ctx, &state, &theme);
            idle(host.as_mut(), ctx);
            let native = semantic_snapshot(host.as_mut(), ctx, (500., 400.)).unwrap();
            let ranges: Vec<_> = native
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Slider)
                .collect();
            assert_eq!(ranges.len(), 4, "SV has two axes; hue/alpha each have one");
            for name in ["Saturation (%)", "Brightness (%)"] {
                assert_eq!(
                    ranges
                        .iter()
                        .filter(|n| n.name.as_deref() == Some(name))
                        .count(),
                    1
                );
            }
            // Hue/alpha are composed official Sliders: the named Root group labels its
            // range through labelled_by, rather than rewriting Root aria-label as Thumb text.
            for name in ["Hue (degrees)", "Alpha (0–255)"] {
                let group = native
                    .nodes
                    .iter()
                    .find(|n| n.role == SemanticRole::Group && n.name.as_deref() == Some(name))
                    .expect("Missing named channel group");
                assert_eq!(
                    ranges
                        .iter()
                        .filter(|n| n.labelled_by == vec![group.id] && n.name.is_none())
                        .count(),
                    1,
                    "Channel input must reference its named group"
                );
            }
            let hex = native
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("RGBA HEX"))
                .unwrap();
            assert_eq!(
                hex.value,
                Some(AutomationValue::Text("#1860C080".to_owned()))
            );
            let picker = &mut host.picker;
            let identity = picker.hex.id();
            picker.context().set_alpha(0).unwrap();
            idle(host.as_mut(), ctx);
            assert_eq!(host.picker.hex.id(), identity);
            assert_eq!(&*host.picker.hex_state.value.get_ref(), "#1860C000");
            assert_eq!(state.value.get_val().a, 128, "preview never persists");
            theme.style.set(Style::Vega);
            idle(host.as_mut(), ctx);
            assert_eq!(host.picker.hex.id(), identity);
        }
    });
}
#[test]
fn close_same_value_reset_and_source_replacement_keep_parts_and_authored_dimensions() {
    with_build_context(|ctx| {
        let state = ColorPickerState::new(Color::WHITE);
        let mut host = host(ctx, &state, &Theme::default());
        idle(host.as_mut(), ctx);
        let context = host.picker.context();
        let ids = (
            host.picker.hex.id(),
            host.picker.hue.id(),
            host.picker.alpha.id(),
        );
        host.picker.hue.control_mut().height(px(18.));
        host.picker.hue.track_mut().height(px(18.));
        context.set_hue(217.).unwrap();
        context.set_hex("#broken").unwrap();
        idle(host.as_mut(), ctx);
        assert!(host.picker.hex_state.invalid.get_val());
        state.active.set(false);
        idle(host.as_mut(), ctx);
        assert_eq!(&*host.picker.hex_state.value.get_ref(), "#FFFFFFFF");
        assert!(!host.picker.hex_state.invalid.get_val());
        assert!(host.picker.hex_state.read_only.get_val());
        assert!(!context.set_alpha(12).unwrap());
        assert_eq!(host.picker.hue.control_mut().get_base().get_size().1, 18.);
        state.value.set(Color {
            r: 12,
            g: 34,
            b: 56,
            a: 7,
        });
        state.active.set(true);
        idle(host.as_mut(), ctx);
        assert_eq!(&*host.picker.hex_state.value.get_ref(), "#0C223807");
        assert_eq!(
            ids,
            (
                host.picker.hex.id(),
                host.picker.hue.id(),
                host.picker.alpha.id()
            )
        );
        assert_eq!(host.picker.hue.control_mut().get_base().get_size().1, 18.);
        ctx.remove(host.picker.id()).unwrap();
        assert!(context.snapshot().is_err());
    });
}
