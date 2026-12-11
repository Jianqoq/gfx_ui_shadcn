//! A GroupLabel publishes the actual native label only after the host commits its subtree.
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, SourceElement},
    owner::{Owner, on_native_retire},
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Text},
    ids::ElementId,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::{SemanticRole, SemanticsHandle},
    text::TextStyle,
    var::State,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

/// Source element identity and data attributes of a rendered Group or GroupLabel.
#[derive(Clone, Copy)]
pub struct SelectGroupPartProps<'a> {
    pub source_element: SourceElement,
    pub attributes: Option<&'a State<Attributes>>,
}

impl Default for SelectGroupPartProps<'_> {
    fn default() -> Self {
        Self {
            source_element: SourceElement::Other,
            attributes: None,
        }
    }
}

fn configure_source(
    ctx: &BuildContext,
    source: &Provider,
    bindings: &Bindings,
    slot: &'static str,
    props: SelectGroupPartProps<'_>,
) -> anyhow::Result<()> {
    source.set_source_element(Some(props.source_element));
    let authored = props.attributes.cloned();
    let input = authored.as_ref().map(State::dependency);
    let attributes = bindings.value(input, move || {
        let mut attributes = Attributes::default().with("slot", slot);
        if let Some(authored) = &authored {
            attributes.overlay(&authored.get_ref());
        }
        attributes
    });
    source.bind(ctx, attributes.as_state())
}

struct Group {
    owner: Owner,
    semantics: SemanticsHandle,
    label: Cell<Option<ElementId>>,
}

#[derive(Clone)]
pub struct SelectGroupContext(Rc<Group>);

impl SelectGroupContext {
    fn register(&self, label: ElementId) {
        if self.0.label.replace(Some(label)) != Some(label) {
            self.0.semantics.set_labelled_by(vec![label]);
        }
    }

    fn withdraw(&self, label: ElementId) {
        if self.0.label.get() == Some(label) {
            self.0.label.set(None);
            self.0.semantics.clear_labelled_by();
        }
    }
}

#[derive(Default)]
struct GroupIndex(RefCell<HashMap<ElementId, Weak<Group>>>);

impl GroupIndex {
    fn nearest(
        &self,
        ctx: &BuildContext,
        label: ElementId,
    ) -> anyhow::Result<Option<SelectGroupContext>> {
        let groups = self.0.borrow();
        Ok(ctx
            .tree
            .node(label)?
            .ancestors()
            .skip(1)
            .find_map(|ancestor| groups.get(&ancestor.id()).and_then(Weak::upgrade))
            .map(SelectGroupContext))
    }
}

/// The standard Group hosts native dynamic children.
pub type SelectGroup = SelectGroupWithRoot<DynChildren>;

/// Select Group rendered on the caller's layout and accessibility node.
#[component(hierarchy:root,initialize:initialize)]
pub struct SelectGroupWithRoot<W: Widget + StyleExt + WidgetTraceNode + 'static> {
    #[child]
    pub root: W,
    #[default(None)]
    context: Option<SelectGroupContext>,
    #[default(None)]
    source: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl<W: Widget + StyleExt + WidgetTraceNode + 'static> SelectGroupWithRoot<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.as_mut();
        let id = root.id();
        let context = SelectGroupContext(Rc::new(Group {
            owner: Owner::new(ctx, root, "Select Group")?,
            semantics: root.semantics_handle(),
            label: Cell::new(None),
        }));
        let index = ctx.window_shared(GroupIndex::default);
        if let Some(groups) = index.upgrade() {
            groups.0.borrow_mut().insert(id, Rc::downgrade(&context.0));
        }
        on_native_retire(ctx, root, move || {
            if let Some(groups) = index.upgrade() {
                groups.0.borrow_mut().remove(&id);
            }
        })?;
        self.context = Some(context);
        self.source = Some(Provider::slot(ctx, root, "select-group")?);
        self.bindings.attach(ctx, id)?;
        root.semantic_role(SemanticRole::Group)
            .flex_direction(flex_column())
            .gap(px(0.))
            .pad(px(4.));
        Ok(())
    }

    pub fn context(&self) -> SelectGroupContext {
        self.context.as_ref().unwrap().clone()
    }

    /// Configure the actual root while keeping the group's logical label context.
    pub fn configure_rendered(
        &mut self,
        ctx: &BuildContext,
        props: SelectGroupPartProps<'_>,
        render: impl FnOnce(&mut W),
    ) -> gfx_ui::errors::Result<()> {
        self.context.as_ref().unwrap().0.owner.validate(ctx)?;
        self.bindings.clear();
        configure_source(
            ctx,
            self.source.as_ref().unwrap(),
            &self.bindings,
            "select-group",
            props,
        )?;
        render(self.root.as_mut());
        Ok(())
    }
}

enum GroupScope {
    Nearest,
    Explicit(SelectGroupContext),
}

#[derive(Default)]
struct LabelMembership(RefCell<Option<SelectGroupContext>>);

impl LabelMembership {
    fn update(&self, id: ElementId, group: Option<SelectGroupContext>) {
        let unchanged = match (&*self.0.borrow(), &group) {
            (Some(previous), Some(next)) => Rc::ptr_eq(&previous.0, &next.0),
            (None, None) => true,
            _ => false,
        };
        if unchanged {
            return;
        }
        if let Some(previous) = self.0.replace(group.clone()) {
            previous.withdraw(id);
        }
        if let Some(group) = group {
            group.register(id);
        }
    }
}

/// The standard, single-text GroupLabel.
pub type SelectLabel = SelectLabelWithRoot<Text>;

/// GroupLabel whose composed native children provide the reference text.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct SelectLabelWithRoot<W: Widget + StyleExt + WidgetTraceNode + 'static> {
    #[child]
    pub root: W,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    source: Option<Provider>,
    #[default(Weak::new())]
    index: Weak<GroupIndex>,
    #[default(None)]
    scope: Option<GroupScope>,
    #[default(None)]
    prepared: Option<u64>,
    #[default(Rc::new(LabelMembership::default()))]
    membership: Rc<LabelMembership>,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl<W: Widget + StyleExt + WidgetTraceNode + 'static> SelectLabelWithRoot<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.root.id();
        self.source = Some(Provider::slot(ctx, self.root.as_ref(), "select-label")?);
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Select Label")?);
        self.index = ctx.window_shared(GroupIndex::default);
        self.bindings.attach(ctx, id)?;
        let membership = self.membership.clone();
        on_native_retire(ctx, self.root.as_ref(), move || membership.update(id, None))?;
        Ok(())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let Some(scope) = &self.scope else {
            return Ok(());
        };
        let generation = ctx.tree.structure_generation();
        if self.prepared == Some(generation) {
            return Ok(());
        }
        let id = self.id();
        let group = match scope {
            GroupScope::Nearest => match self.index.upgrade() {
                Some(index) => index.nearest(ctx, id)?,
                None => None,
            },
            GroupScope::Explicit(group) => {
                group.0.owner.validate(ctx).is_ok().then(|| group.clone())
            }
        };
        self.prepared = Some(generation);
        self.membership.update(id, group);
        Ok(())
    }

    /// Configure the actual label root. Omit the group to use the nearest native Select Group.
    pub fn configure_rendered(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        group: Option<&SelectGroupContext>,
        props: SelectGroupPartProps<'_>,
        render: impl FnOnce(&mut W),
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        if let Some(group) = group {
            group.0.owner.validate(ctx)?;
        }
        self.bindings.clear();
        configure_source(
            ctx,
            self.source.as_ref().unwrap(),
            &self.bindings,
            "select-label",
            props,
        )?;
        let style = theme.style.clone();
        let x = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(
                if style.get_val() == crate::style::Style::Nova {
                    6.
                } else {
                    8.
                },
            )
        });
        let style = theme.style.clone();
        let y = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(
                if style.get_val() == crate::style::Style::Nova {
                    4.
                } else {
                    6.
                },
            )
        });
        self.root
            .semantic_role(SemanticRole::Label)
            .pad_left(&x)
            .pad_right(&x)
            .pad_top(&y)
            .pad_bottom(&y);
        self.root
            .semantics_handle()
            .set_name_from_descendant_text(true);
        let tokens = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([tokens.dependency()], move || TextStyle {
                    family: Some(FONT_FAMILY),
                    font_size: Some(12.),
                    line_height: Some(16.0.into()),
                    color: Some(Brush::Solid(tokens.get_val().muted_foreground)),
                    ..Default::default()
                }),
        )?;
        render(self.root.as_mut());
        self.scope = Some(
            group
                .cloned()
                .map_or(GroupScope::Nearest, GroupScope::Explicit),
        );
        self.prepared = None;
        Ok(())
    }
}

impl SelectLabelWithRoot<Text> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        group: &SelectGroupContext,
        label: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_rendered(
            ctx,
            theme,
            Some(group),
            SelectGroupPartProps::default(),
            |root| {
                root.text(label.to_owned()).accessible_name(label);
            },
        )
    }
}

#[cfg(test)]
mod tests;
