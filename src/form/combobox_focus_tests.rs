use super::*;
use crate::{
    combobox::{Combobox, ComboboxInput, ComboboxInputProps, ComboboxState, ComboboxTrigger},
    test_frames::idle,
    theme::{FONT_INTER, Theme},
};
use gfx_ui::{elements::Rect, layout::StyleExt, prelude::*, testing::with_build_context};
use serde_json::Value;

#[component(hierarchy:root {form {combo trigger}})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    combo: Combobox,
    #[child]
    trigger: ComboboxTrigger,
}

#[test]
fn required_portal_validation_focuses_the_same_disclosure_as_the_official_combobox() {
    let profiles: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/combobox-validation-browser.json"
    ))
    .unwrap();
    for profile in profiles.iter().filter(|profile| {
        matches!(
            profile["kind"].as_str(),
            Some("portal" | "portal-open" | "portal-open-no-disclosure")
        )
    }) {
        with_build_context(|ctx| {
            let kind = profile["kind"].as_str().unwrap();
            let shown = kind.starts_with("portal-open");
            let disclose_inside_popup = !kind.ends_with("no-disclosure");
            let theme = Theme::default();
            theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            theme.provide_window_text_style(ctx).unwrap();
            let mut host = Host::build(ctx).unwrap();
            host.root.width(px(480.)).height(px(420.));
            host.form
                .configure(ctx, Default::default(), Default::default())
                .unwrap();
            let form = host.form.context();
            let state = ComboboxState::<String>::new(None);
            state.required.set(true);
            host.combo
                .configure(ctx, &state, Default::default(), None, Some("en-US"))
                .unwrap();
            let combo = host.combo.context();
            form.bind(
                ctx,
                host.combo.as_ref(),
                FieldProps {
                    name: Some("fruit"),
                },
            )
            .unwrap();
            host.trigger
                .configure(ctx, &theme, &combo, Default::default())
                .unwrap();
            let trigger = host.trigger.id();
            let body_theme = theme.clone();
            host.combo
                .set_content::<ComboboxInput, _>(
                    ctx,
                    &theme,
                    Default::default(),
                    move |popup, ctx, combo| {
                        popup.body_mut().configure(
                            ctx,
                            &body_theme,
                            combo,
                            ComboboxInputProps {
                                show_trigger: disclose_inside_popup,
                                ..Default::default()
                            },
                        )?;
                        popup.body_mut().width(px(220.));
                        Ok(())
                    },
                )
                .unwrap();
            if shown {
                combo.open().unwrap();
            }
            let scene = idle(host.as_mut(), ctx, (480., 420.)).unwrap();
            let (_, invalid) = form.model().unwrap().collect(ctx).unwrap();
            let report = &profile["states"][1];
            assert_eq!(report["action"], "report");
            assert_eq!(report["result"], false);
            let focus = match report["focusedElement"]["slot"].as_str().unwrap() {
                "combobox-trigger" => trigger,
                "input-group-button" => {
                    let node = scene
                        .nodes
                        .iter()
                        .find(|node| node.visible && node.name.as_deref() == Some("Show options"))
                        .expect("rendered disclosure in the ComboBox popup");
                    ElementId::new(node.id.as_u64())
                }
                slot => panic!("unexpected official validation focus slot {slot}"),
            };
            assert_eq!(invalid.and_then(|field| field.focus), Some(focus), "{kind}");
        });
    }
}
