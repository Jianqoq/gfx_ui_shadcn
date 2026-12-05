use super::*;
use gfx_ui::{
    build::Widget,
    elements::Rect,
    lib::tokio,
    testing::{with_build_context, with_message_bus},
};

fn commit() -> Commit {
    with_build_context(|ctx| Commit {
        target: Rect::build(ctx).unwrap().id(),
        revision: 1,
        valid: true,
        on_change: true,
    })
}

#[test]
fn checkbox_async_validation_factory_can_retire_its_own_request() {
    with_message_bus::<CheckboxValidationCompletion, _>(|sender, _| {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let executor = AsyncExecutor::new(runtime.handle().clone(), sender.clone());
        let task = Rc::new(Task::default());
        let weak = Rc::downgrade(&task);
        let validator = CheckboxFieldAsyncValidator::<[String]>::new(&executor, move |_, _, _| {
            weak.upgrade().unwrap().cancel();
            async { Ok(None) }
        });
        task.start(&validator, Vec::new(), Default::default(), commit())
            .unwrap();
        assert!(
            task.active.get().is_none(),
            "retired validation was armed by its own factory"
        );
    });
}

#[test]
fn checkbox_async_validation_cancellation_rejects_an_already_queued_result() {
    with_message_bus::<CheckboxValidationCompletion, _>(|sender, receiver| {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let executor = AsyncExecutor::new(runtime.handle().clone(), sender.clone());
        let task = Task::default();
        let validator = CheckboxFieldAsyncValidator::<[String]>::new(&executor, |_, _, _| async {
            Ok(Some(vec!["older error".into()]))
        });
        task.start(&validator, Vec::new(), Default::default(), commit())
            .unwrap();
        let result = runtime.block_on(async {
            tokio::time::timeout(Duration::from_secs(2), async {
                loop {
                    if let Ok(result) = receiver.try_recv::<CheckboxValidationCompletion>() {
                        break result;
                    }
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            })
            .await
            .unwrap()
        });
        assert!(task.owns(&result));
        task.cancel();
        assert!(!task.apply(result));
        assert!(task.take_result().unwrap().is_none());
    });
}
