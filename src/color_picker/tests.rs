use super::{model::Model, *};
use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};
use std::cell::RefCell;
fn c(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}
#[test]
fn observation_includes_invalid_latent_drafts_and_drop_cancels_pending_dispatch() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = ColorPickerState::new(Color::WHITE);
        model.configure(ctx, &state, Default::default()).unwrap();
        let context = model.context();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let output = seen.clone();
        let subscription = context
            .observe(move |snapshot| output.borrow_mut().push(snapshot))
            .unwrap();
        assert_eq!(seen.borrow().len(), 1);
        context.set_hue(217.).unwrap();
        context.set_hex("#partial").unwrap();
        assert_eq!(seen.borrow().len(), 3);
        assert_eq!(seen.borrow()[1].hue, 217.);
        assert!(!seen.borrow()[2].valid);
        assert_eq!(seen.borrow()[2].preview, Color::WHITE);
        drop(subscription);
        context.cancel().unwrap();
        assert_eq!(seen.borrow().len(), 3);
        let slot = Rc::new(RefCell::new(None));
        let pending = slot.clone();
        let _first = model.revision().watch(move |_| {
            pending.borrow_mut().take();
        });
        let output = seen.clone();
        *slot.borrow_mut() = Some(
            context
                .observe(move |snapshot| output.borrow_mut().push(snapshot))
                .unwrap(),
        );
        let count = seen.borrow().len();
        context.set_alpha(0).unwrap();
        assert_eq!(
            seen.borrow().len(),
            count,
            "a canceled copied subscription must not run"
        );
        ctx.remove(root.id()).unwrap();
        assert!(context.observe(|_| {}).is_err());
    });
}
#[test]
fn rejected_dynamic_candidates_cannot_replace_another_editors_committed_source() {
    use gfx_ui::{elements::DynChildren, testing::semantic_snapshot};
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = ColorPickerState::new(Color::BLUE);
        model.configure(ctx, &state, Default::default()).unwrap();
        let candidate = model.clone();
        let mut pending = DynChildren::build(ctx).unwrap();
        pending
            .handle()
            .push_with::<Rect, _>(move |_, ctx| {
                candidate.configure(ctx, &ColorPickerState::new(Color::RED), Default::default())?;
                Err(anyhow::anyhow!("Reject candidate").into())
            })
            .unwrap();
        assert!(semantic_snapshot(pending.as_mut(), ctx, (100., 100.)).is_err());
        assert_eq!(model.context().snapshot().unwrap().preview, Color::BLUE);
        state.value.set(Color::GREEN);
        assert_eq!(model.context().snapshot().unwrap().preview, Color::GREEN);
    });
}
#[test]
fn preview_never_persists_and_cancel_close_and_reopen_use_the_latest_committed_color() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = ColorPickerState::new(c(1, 35, 171, 128));
        let seen = Rc::new(RefCell::new(Vec::new()));
        let recorded = seen.clone();
        model
            .configure(
                ctx,
                &state,
                ColorPickerEvents {
                    on_preview: Some(Rc::new(move |value| recorded.borrow_mut().push(value))),
                    ..Default::default()
                },
            )
            .unwrap();
        let context = model.context();
        context.set_hex("#FF003300").unwrap();
        assert_eq!(state.value.get_val(), c(1, 35, 171, 128));
        assert_eq!(context.snapshot().unwrap().preview, c(255, 0, 51, 0));
        assert!(context.commit().unwrap());
        assert_eq!(state.value.get_val(), c(255, 0, 51, 0));
        context.set_alpha(255).unwrap();
        state.active.set(false);
        let closed = context.snapshot().unwrap();
        assert_eq!(closed.preview, state.value.get_val());
        assert_eq!(closed.hex, "#FF003300");
        assert!(!closed.dirty);
        assert!(!context.set_alpha(42).unwrap());
        state.value.set(c(3, 5, 7, 9));
        state.active.set(true);
        assert_eq!(context.snapshot().unwrap().preview, c(3, 5, 7, 9));
        assert_eq!(seen.borrow().last(), Some(&c(3, 5, 7, 9)));
        context.set_hex("#12345678").unwrap();
        context.cancel().unwrap();
        assert_eq!(context.snapshot().unwrap().hex, "#03050709");
    });
}
#[test]
fn six_digit_hex_replaces_existing_alpha_and_eight_digit_hex_remains_editable() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = ColorPickerState::new(c(42, 46, 57, 128));
        model.configure(ctx, &state, Default::default()).unwrap();
        let context = model.context();

        for (input, alpha) in [("#2A2E39", 255), ("#2A2E3980", 128)] {
            assert!(context.set_hex(input).unwrap());
            let draft = context.snapshot().unwrap();
            assert_eq!(draft.hex, input);
            assert!(draft.valid && draft.dirty);
            assert_eq!(draft.preview, c(42, 46, 57, alpha));
            assert_ne!(draft.preview, state.value.get_val());
            assert!(context.commit().unwrap());
            assert_eq!(state.value.get_val(), draft.preview);
        }
    });
}

#[test]
fn same_rgba_resets_clear_invalid_hex_and_latent_gray_hue_and_wake_the_view() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = ColorPickerState::new(c(128, 128, 128, 17));
        model.configure(ctx, &state, Default::default()).unwrap();
        let context = model.context();
        context.set_hue(137.).unwrap();
        assert_eq!(context.snapshot().unwrap().preview, state.value.get_val());
        assert_eq!(context.snapshot().unwrap().hue, 137.);
        context.set_hex("#invalid").unwrap();
        assert!(!context.snapshot().unwrap().valid);
        assert!(!context.commit().unwrap());
        let reset = model.reset_version();
        let revision = model.revision().get_val();
        state.value.set(state.value.get_val());
        let restored = context.snapshot().unwrap();
        assert_eq!(restored.hex, "#80808011");
        assert_eq!(restored.hue, 0.);
        assert!(restored.valid);
        assert!(model.reset_version() > reset && model.revision().get_val() > revision);
        assert_eq!(state.value.get_val(), c(128, 128, 128, 17));
    });
}
#[test]
fn canceled_and_failed_apply_keep_the_draft_without_persisting() {
    with_build_context(|ctx| {
        for failure in [false, true] {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let state = ColorPickerState::new(Color::BLACK);
            model
                .configure(
                    ctx,
                    &state,
                    ColorPickerEvents {
                        on_commit: Some(Rc::new(move |change| {
                            if failure {
                                Err(anyhow::anyhow!("Save failed"))
                            } else {
                                change.cancel();
                                Ok(())
                            }
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            let context = model.context();
            context.set_hex("#12345678").unwrap();
            let result = context.commit();
            assert_eq!(result.is_err(), failure);
            if !failure {
                assert!(!result.unwrap());
            }
            assert_eq!(state.value.get_val(), Color::BLACK);
            assert_eq!(context.snapshot().unwrap().preview, c(18, 52, 86, 120));
            assert!(context.snapshot().unwrap().dirty);
        }
    });
}
#[test]
fn apply_uses_the_accepted_payload_and_host_publications_always_win() {
    with_build_context(|ctx| {
        for host in [false, true] {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let state = ColorPickerState::new(Color::BLACK);
            let published = state.value.clone();
            model
                .configure(
                    ctx,
                    &state,
                    ColorPickerEvents {
                        on_commit: Some(Rc::new(move |change| {
                            if host {
                                published.set(c(1, 2, 3, 4));
                            } else {
                                change.value = c(5, 6, 7, 8);
                            }
                            Ok(())
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            let context = model.context();
            context.set_hex("#12345678").unwrap();
            assert_eq!(context.commit().unwrap(), !host);
            let expected = if host { c(1, 2, 3, 4) } else { c(5, 6, 7, 8) };
            assert_eq!(state.value.get_val(), expected);
            assert_eq!(context.snapshot().unwrap().preview, expected);
        }
    });
}
#[test]
fn a_newer_draft_or_explicit_cancel_inside_apply_retires_the_old_proposal() {
    with_build_context(|ctx| {
        for cancel in [false, true] {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let context = model.context();
            let current = context.clone();
            let state = ColorPickerState::new(Color::BLACK);
            model
                .configure(
                    ctx,
                    &state,
                    ColorPickerEvents {
                        on_commit: Some(Rc::new(move |_| {
                            if cancel {
                                current.cancel()?;
                            } else {
                                current.set_hex("#01020304")?;
                            }
                            Ok(())
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            context.set_hex("#12345678").unwrap();
            assert!(
                !context.commit().unwrap(),
                "a newer editing intent must supersede Apply"
            );
            assert_eq!(state.value.get_val(), Color::BLACK);
            assert_eq!(
                context.snapshot().unwrap().preview,
                if cancel { Color::BLACK } else { c(1, 2, 3, 4) }
            );
        }
    });
}
#[test]
fn accepted_apply_can_close_or_disable_the_session_and_host_can_publish_the_same_proposal() {
    with_build_context(|ctx| {
        for host in [false, true] {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let state = ColorPickerState::new(Color::BLACK);
            let captured = state.clone();
            model
                .configure(
                    ctx,
                    &state,
                    ColorPickerEvents {
                        on_commit: Some(Rc::new(move |change| {
                            captured.active.set(false);
                            captured.disabled.set(true);
                            if host {
                                captured.value.set(change.value);
                            }
                            Ok(())
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            let context = model.context();
            context.set_hex("#12345678").unwrap();
            assert!(context.commit().unwrap());
            assert_eq!(state.value.get_val(), c(18, 52, 86, 120));
            assert_eq!(context.snapshot().unwrap().preview, state.value.get_val());
        }
    });
}
#[test]
fn reentrant_preview_source_changes_win_and_retirement_restores_without_retaining_a_live_context() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = ColorPickerState::new(Color::BLACK);
        let source = state.value.clone();
        model
            .configure(
                ctx,
                &state,
                ColorPickerEvents {
                    on_preview: Some(Rc::new(move |value| {
                        if value == c(18, 52, 86, 120) {
                            source.set(c(1, 2, 3, 4));
                        }
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        let context = model.context();
        assert!(!context.set_hex("#12345678").unwrap());
        assert_eq!(context.snapshot().unwrap().preview, c(1, 2, 3, 4));
        context.set_alpha(255).unwrap();
        ctx.remove(root.id()).unwrap();
        assert!(context.snapshot().is_err());
        assert!(context.set_alpha(7).is_err());
        assert_eq!(state.value.get_val(), c(1, 2, 3, 4));
    });
}
#[test]
fn disability_requests_a_frame_without_resetting_or_persisting_the_draft() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = ColorPickerState::new(Color::BLACK);
        model.configure(ctx, &state, Default::default()).unwrap();
        let context = model.context();
        context.set_hex("#12345678").unwrap();
        let revision = model.revision().get_val();
        let reset = model.reset_version();
        state.disabled.set(true);
        assert!(model.revision().get_val() > revision);
        assert_eq!(model.reset_version(), reset);
        assert_eq!(context.snapshot().unwrap().preview, c(18, 52, 86, 120));
        assert!(!context.commit().unwrap());
        assert_eq!(state.value.get_val(), Color::BLACK);
    });
}
#[test]
fn replacement_callback_resources_see_the_new_ready_draft_and_their_newer_edit_survives() {
    struct Resource {
        context: ColorPickerContext,
        seen: Rc<RefCell<Vec<(Color, Color)>>>,
    }
    impl Drop for Resource {
        fn drop(&mut self) {
            let snapshot = self.context.snapshot().unwrap();
            self.seen
                .borrow_mut()
                .push((snapshot.value, snapshot.preview));
            self.context.set_hex("#AABBCCDD").unwrap();
        }
    }
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let context = model.context();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let resource = Resource {
            context: context.clone(),
            seen: seen.clone(),
        };
        model
            .configure(
                ctx,
                &ColorPickerState::new(Color::BLACK),
                ColorPickerEvents {
                    on_commit: Some(Rc::new(move |_| {
                        let _ = &resource;
                        Ok(())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        let replacement = ColorPickerState::new(Color::BLUE);
        assert!(
            model
                .configure(ctx, &replacement, Default::default())
                .unwrap()
        );
        assert_eq!(&*seen.borrow(), &[(Color::BLUE, Color::BLUE)]);
        assert_eq!(context.snapshot().unwrap().preview, c(170, 187, 204, 221));
        assert_eq!(replacement.value.get_val(), Color::BLUE);
    });
}
#[test]
fn unconfigured_context_actions_report_missing_configuration() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let context = model.context();
        assert!(context.snapshot().is_err());
        assert!(context.set_hex("#12345678").is_err());
        assert!(context.commit().is_err());
        assert!(context.cancel().is_err());
    });
}
#[test]
fn foreign_configuration_is_rejected_before_retiring_the_existing_source() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = ColorPickerState::new(Color::BLACK);
        model.configure(ctx, &state, Default::default()).unwrap();
        with_build_context(|foreign| {
            assert!(
                model
                    .configure(
                        foreign,
                        &ColorPickerState::new(Color::RED),
                        Default::default()
                    )
                    .is_err()
            );
        });
        state.value.set(Color::BLUE);
        assert_eq!(model.context().snapshot().unwrap().preview, Color::BLUE);
        state.disabled.set(true);
        assert!(!model.context().set_hex("#12345678").unwrap());
        assert!(model.context().set_saturation_value(f64::NAN, 1.).is_err());
    });
}
