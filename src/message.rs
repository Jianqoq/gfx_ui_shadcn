//! Independent native parts of the pinned Base Message component. Content is caller-owned.
mod context;
mod skin;
use crate::{data, theme::Theme};
use context::{Kind, Part};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    macros::component,
    var::{State, StateCell},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageAlign {
    #[default]
    Start,
    End,
}
impl MessageAlign {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct MessageProps<'a> {
    pub align: MessageAlign,
    pub align_source: Option<&'a StateCell<MessageAlign>>,
}
macro_rules! part {
    ($name:ident, $kind:ident) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            #[view_transform]
            pub root: DynChildren,
            #[default(None)]
            part: Option<Part>,
            #[default(None)]
            data: Option<data::Provider>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::$kind)?);
                let source = data::Provider::new(ctx, self.root.as_ref())?;
                if Kind::$kind == Kind::Message {
                    source.set_named_group(data::source::NamedGroup::Message);
                }
                self.data = Some(source);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().prepare(ctx)
            }
        }
    };
}
part!(MessageGroup, Group);
part!(Message, Message);
part!(MessageAvatar, Avatar);
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct MessageContent {
    #[child]
    #[view_transform]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(None)]
    selectors: Option<data::Reading>,
    #[default(None)]
    selector_stamp: Option<(u64, u64, u64, bool)>,
}
impl MessageContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Content)?);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        self.selectors = Some(data::Reading::new(
            ctx,
            std::rc::Rc::downgrade(&self.root.get_base().get_redraw_signal()),
        ));
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.prepare(ctx)?;
        let data = self.selectors.as_ref().unwrap();
        let end = part.indexed.facts().get_val().end;
        let stamp = (
            ctx.tree.structure_generation(),
            data.revision(),
            data.presence_revision(),
            end,
        );
        if self.selector_stamp == Some(stamp) {
            return Ok(());
        }
        let mut declarations = Vec::new();
        if end {
            let mut pending: Vec<_> = ctx.tree.node(self.id())?.child_ids().collect();
            while let Some(id) = pending.pop() {
                if !data.is_mounted(ctx, id) {
                    continue;
                }
                if data.source_parent(ctx, id)? == Some(self.id()) && data.contains(ctx, id, "slot")
                {
                    declarations.push((id, Some(gfx_ui::prelude::align_end())));
                }
                pending.extend(ctx.tree.node(id)?.child_ids());
            }
        }
        // Preserve current caller bindings under the source's structural selector. No
        // cached style snapshot is restored when a slot, ancestor or alignment changes.
        ctx.set_child_alignments(self.root.as_ref(), declarations)?;
        self.selector_stamp = Some(stamp);
        Ok(())
    }
}
part!(MessageHeader, Header);
part!(MessageFooter, Footer);
impl Message {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: MessageProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.indexed.validate(ctx)?;
        part.indexed.bindings.clear();
        let align = props
            .align_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.align));
        let attrs = State::new(data::Attributes::default());
        self.data.as_ref().unwrap().bind(ctx, &attrs)?;
        part.indexed.bindings.watch(&align, move |align| {
            attrs.set_if_changed(
                data::Attributes::default()
                    .with("slot", "message")
                    .with("align", align.as_str()),
            );
        });
        skin::apply(ctx, &mut self.root, part, theme, Kind::Message)
    }
}
macro_rules! configure {
    ($name:ident, $kind:ident, $slot:literal) => {
        impl $name {
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                let part = self.part.as_ref().unwrap();
                part.indexed.validate(ctx)?;
                part.indexed.bindings.clear();
                self.data.as_ref().unwrap().bind(
                    ctx,
                    &State::new(data::Attributes::default().with("slot", $slot)),
                )?;
                skin::apply(ctx, &mut self.root, part, theme, Kind::$kind)
            }
        }
    };
}
configure!(MessageGroup, Group, "message-group");
configure!(MessageAvatar, Avatar, "message-avatar");
configure!(MessageContent, Content, "message-content");
configure!(MessageHeader, Header, "message-header");
configure!(MessageFooter, Footer, "message-footer");
#[cfg(test)]
mod tests;
