//! Base Field.Item publishes local availability to the nearest Checkbox item.
use super::labelable::{Member, Role};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, SourceElement},
    scoped,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle},
    errors::Result,
    macros::component,
    var::StateCell,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ItemDisabled(pub bool);

/// The Base UI item wrapper. A nested item supplies its own local disability.
#[component(hierarchy:root, initialize:initialize)]
pub struct FieldItem {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    scope: Option<scoped::Provider<ItemDisabled>>,
    #[default(None)]
    labelable: Option<Member>,
    #[default(None)]
    data: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl FieldItem {
    fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let root = self.root.as_ref();
        self.scope = Some(scoped::Provider::new(ctx, root)?);
        self.labelable = Some(Member::attach(ctx, root, Role::Scope, true)?);
        let data = Provider::new(ctx, root)?;
        data.set_source_element(Some(SourceElement::Other));
        self.data = Some(data);
        self.bindings.attach(ctx, self.id())
    }

    pub fn configure(&mut self, ctx: &BuildContext, disabled: &StateCell<bool>) -> Result<()> {
        let scope = self.scope.as_ref().unwrap();
        let data = self.data.as_ref().unwrap();
        ctx.validate_owner(self.id())?;
        scope.prepare(ctx)?;
        data.validate(ctx)?;
        self.bindings.clear();
        let availability = scope.value();
        self.bindings.watch(disabled, move |disabled| {
            availability.set_if_changed(ItemDisabled(disabled));
        });
        let disabled = disabled.clone();
        let attributes = self.bindings.value([disabled.dependency()], move || {
            if disabled.get_val() {
                Attributes::default().with("disabled", "")
            } else {
                Attributes::default()
            }
        });
        Ok(data.bind(ctx, attributes.as_state())?)
    }

    pub fn handle(&self) -> DynChildrenHandle {
        self.root.handle()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_item_inherits_by_nearest_scope_and_keeps_native_input_availability_live() {
        use crate::{
            checkable::CheckableState,
            checkbox::Checkbox,
            form::{FieldProps, Form},
            theme::Theme,
        };
        use gfx_ui::testing::with_build_context;

        #[component(hierarchy:form {outer {direct inner {nested}}})]
        struct Scene {
            #[child]
            form: Form,
            #[child]
            outer: FieldItem,
            #[child]
            inner: FieldItem,
            #[child]
            direct: Checkbox,
            #[child]
            nested: Checkbox,
        }

        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            let form = scene.form.context();
            let outer = StateCell::new(true);
            let inner = StateCell::new(false);
            scene.outer.configure(ctx, &outer).unwrap();
            scene.inner.configure(ctx, &inner).unwrap();
            let theme = Theme::default();
            let checked = CheckableState::new(true);
            checked.unchecked_value.set(Some("off".into()));
            for (name, checkbox) in [
                ("direct", scene.direct.as_mut()),
                ("nested", scene.nested.as_mut()),
            ] {
                checkbox
                    .configure(
                        ctx,
                        &theme,
                        &checked,
                        Default::default(),
                        Default::default(),
                    )
                    .unwrap();
                form.bind(ctx, checkbox, FieldProps { name: Some(name) })
                    .unwrap();
            }
            let direct = scene.direct.context();
            let nested = scene.nested.context();
            assert!(direct.snapshot().unwrap().disabled);
            assert!(!nested.snapshot().unwrap().disabled);
            assert_eq!(
                form.data(ctx).unwrap().entries,
                [("nested".into(), "on".into())]
            );

            inner.set(true);
            assert!(nested.snapshot().unwrap().disabled);
            assert!(form.data(ctx).unwrap().entries.is_empty());
            outer.set(false);
            assert!(!direct.snapshot().unwrap().input_disabled);
            assert!(nested.snapshot().unwrap().input_disabled);
            assert_eq!(
                form.data(ctx).unwrap().entries,
                [("direct".into(), "on".into())]
            );

            let replacement = StateCell::new(false);
            scene.inner.configure(ctx, &replacement).unwrap();
            inner.set(false);
            inner.set(true);
            assert!(!nested.snapshot().unwrap().disabled);
            assert_eq!(form.data(ctx).unwrap().entries.len(), 2);

            outer.set(true);
            ctx.tree
                .set_children(scene.inner.id(), &[scene.nested.id(), scene.direct.id()])
                .unwrap();
            scene.direct.before_compute_layout(ctx, true).unwrap();
            assert!(!direct.snapshot().unwrap().input_disabled);
            assert_eq!(form.data(ctx).unwrap().entries.len(), 2);
            checked.checked.set(false);
            checked.required.set(true);
            assert!(!form.check_validity(ctx).unwrap());
            assert_eq!(
                form.data(ctx).unwrap().entries,
                [
                    ("nested".into(), "off".into()),
                    ("direct".into(), "off".into())
                ]
            );
            replacement.set(true);
            assert!(form.check_validity(ctx).unwrap());
            assert!(form.data(ctx).unwrap().entries.is_empty());
        });
    }
}
