//! Shared source metadata and layout for the standalone and connected separators.
use super::{Orientation, SeparatorProps, SeparatorSurface};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, Reading, SourceElement},
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    ids::ElementId,
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{AlignSelf, Dimension},
    prelude::*,
    semantics::SemanticRole,
    var::{State, StateCell},
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SeparatorKind {
    Standalone,
    ButtonGroup,
    Select,
}
impl SeparatorKind {
    pub(super) fn slot(self) -> &'static str {
        match self {
            Self::Standalone => "separator",
            Self::ButtonGroup => "button-group-separator",
            Self::Select => "select-separator",
        }
    }

    fn default_orientation(self) -> Orientation {
        match self {
            Self::Standalone | Self::Select => Orientation::Horizontal,
            Self::ButtonGroup => Orientation::Vertical,
        }
    }
}

pub(crate) struct SeparatorSkin {
    kind: SeparatorKind,
    pub(crate) bindings: Bindings,
    attributes: State<Attributes>,
    provider: Provider,
    layout: Option<Rc<SelectorLayout>>,
}
impl SeparatorSkin {
    pub(crate) fn new(
        ctx: &mut BuildContext,
        root: &mut impl SeparatorSurface,
        kind: SeparatorKind,
    ) -> gfx_ui::errors::Result<Self> {
        let id = root.id();
        let surface = root.separator_surface_mut();
        ctx.validate_widget_owner(surface)?;
        if id != surface.id() {
            return Err(anyhow::anyhow!("Separator surface must own the render root").into());
        }
        let bindings = Bindings::default();
        bindings.attach(ctx, id)?;
        let orientation = kind.default_orientation();
        let attributes = State::new(orientation.attributes(kind));
        let provider = Provider::new(ctx, root)?;
        provider.bind(ctx, &attributes)?;
        root.semantic_role(SemanticRole::Separator)
            .semantic_orientation(orientation.semantic())
            .flex_shrink(0.0);
        let layout = (kind != SeparatorKind::Select)
            .then(|| SelectorLayout::new(ctx, root, kind))
            .transpose()?;
        Ok(Self {
            kind,
            bindings,
            attributes,
            provider,
            layout,
        })
    }

    pub(crate) fn prepare(&self, ctx: &BuildContext) {
        if let Some(layout) = &self.layout {
            layout.refresh(ctx);
        }
    }

    pub(crate) fn bind_authored_source(
        &self,
        ctx: &BuildContext,
        element: SourceElement,
        authored: Option<&State<Attributes>>,
    ) -> anyhow::Result<()> {
        self.provider.set_source_element(Some(element));
        let Some(authored) = authored.cloned() else {
            return self.provider.bind(ctx, &self.attributes);
        };
        let base = self.attributes.clone();
        let attributes =
            self.bindings
                .value([base.dependency(), authored.dependency()], move || {
                    let mut attributes = base.get_ref().clone();
                    attributes.overlay(&authored.get_ref());
                    attributes
                });
        self.provider.bind(ctx, attributes.as_state())
    }

    pub(crate) fn configure(
        &self,
        root: &mut impl SeparatorSurface,
        theme: &Theme,
        props: SeparatorProps<'_>,
    ) {
        self.bindings.clear();
        let kind = self.kind;
        if kind == SeparatorKind::Select {
            // The Select recipe uses a one-pixel block size and fixed margins for either
            // semantic orientation. Standalone and ButtonGroup use orientation selectors.
            root.height(px(1.))
                .margin_top(px(4.))
                .margin_bottom(px(4.))
                .margin_left(px(-4.))
                .margin_right(px(-4.));
            root.set_pointer_events(PointerEvents::None);
        }
        let tokens = theme.tokens.clone();
        root.separator_surface_mut()
            .color(self.bindings.value([tokens.dependency()], move || {
                let tokens = tokens.get_val();
                Brush::Solid(match kind {
                    SeparatorKind::Standalone | SeparatorKind::Select => tokens.border,
                    SeparatorKind::ButtonGroup => tokens.input,
                })
            }));
        let semantics = root.semantics_handle();
        let attributes = self.attributes.clone();
        let accessible_orientation = props.accessible_orientation;
        let publish = move |orientation: Orientation| {
            attributes.set_if_changed(orientation.attributes(kind));
            semantics.set_orientation(accessible_orientation.unwrap_or(orientation).semantic());
        };
        if let Some(source) = props.orientation_source {
            self.bindings.watch(source, publish);
        } else {
            publish(props.orientation);
        }
    }
}

struct SelectorLayout {
    owner: ElementId,
    axis: StateCell<Option<Orientation>>,
    data: Reading,
    prepared: Cell<Option<(u64, u64)>>,
}

impl SelectorLayout {
    fn new(
        ctx: &mut BuildContext,
        root: &mut impl StyleExt,
        kind: SeparatorKind,
    ) -> anyhow::Result<Rc<Self>> {
        let owner = root.id();
        let layout = Rc::new(Self {
            owner,
            axis: StateCell::new(Some(kind.default_orientation())),
            data: Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal())),
            prepared: Cell::new(None),
        });
        let bindings = Bindings::default();
        bindings.attach(ctx, owner)?;
        let axis = &layout.axis;
        let width = axis.clone();
        let height = axis.clone();
        let align = axis.clone();
        root.width(
            &bindings.cell([axis.dependency()], move || match width.get_val() {
                Some(Orientation::Horizontal) if kind == SeparatorKind::Standalone => {
                    pct(100.0).into()
                }
                Some(Orientation::Vertical) => px(1.0).into(),
                _ => Dimension::auto(),
            }),
        )
        .height(&bindings.cell([axis.dependency()], move || {
            if height.get_val() == Some(Orientation::Horizontal) {
                px(1.0).into()
            } else {
                Dimension::auto()
            }
        }))
        .align_self(&bindings.cell([axis.dependency()], move || {
            (kind == SeparatorKind::ButtonGroup || align.get_val() == Some(Orientation::Vertical))
                .then_some(AlignSelf::STRETCH)
        }));

        if kind == SeparatorKind::ButtonGroup {
            // The group recipe overrides only the active axis and adds its one-pixel inset.
            let inline_axis = axis.clone();
            let inline_margin = bindings.cell([axis.dependency()], move || {
                px(if inline_axis.get_val() == Some(Orientation::Horizontal) {
                    1.0
                } else {
                    0.0
                })
                .into()
            });
            let block_axis = axis.clone();
            let block_margin = bindings.cell([axis.dependency()], move || {
                px(if block_axis.get_val() == Some(Orientation::Vertical) {
                    1.0
                } else {
                    0.0
                })
                .into()
            });
            root.margin_left(&inline_margin)
                .margin_right(&inline_margin)
                .margin_top(&block_margin)
                .margin_bottom(&block_margin);
        }

        // Recheck when a later part publishes after this root has prepared. An orphaned native
        // node can outlive its wrapper and data provider, so the callback must own neither.
        let live = Rc::downgrade(&layout);
        ctx.on_layout_inputs_prepared(owner, move |ctx| {
            Ok(live.upgrade().is_some_and(|layout| layout.refresh(ctx)))
        })?;
        Ok(layout)
    }

    fn refresh(&self, ctx: &BuildContext) -> bool {
        let revision = (self.data.revision(), ctx.tree.structure_generation());
        if self.prepared.replace(Some(revision)) == Some(revision) {
            return false;
        }
        // An authored marker can change or disappear independently of accessible orientation.
        let next = self
            .data
            .read(ctx, self.owner, "orientation", Orientation::from_marker)
            .flatten();
        if self.axis.get_val() == next {
            return false;
        }
        self.axis.set(next);
        true
    }
}
