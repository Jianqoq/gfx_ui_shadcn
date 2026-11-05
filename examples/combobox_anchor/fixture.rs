use gfx_ui_shadcn::{
    combobox::*,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        lib::{peniko::kurbo::Affine, taffy::Dimension},
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    theme::Theme,
};
#[component(hierarchy:root {list})]
pub struct Body {
    #[child]
    pub root: Rect,
    #[child]
    pub list: ComboboxList,
    #[default(None)]
    collection: Option<ComboboxCollection>,
}
#[component(hierarchy:root {owner anchor {input bare_input}})]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    pub owner: Combobox,
    #[child]
    #[view_transform]
    pub anchor: Rect,
    #[child]
    pub input: ComboboxInput,
    #[child]
    pub bare_input: ComboboxChipsInput,
    #[default(StateCell::new(Dimension::length(320.)))]
    width: StateCell<Dimension>,
    #[default(StateCell::new(Dimension::length(72.)))]
    height: StateCell<Dimension>,
    #[default(StateCell::new(Affine::IDENTITY))]
    offset: StateCell<Affine>,
}
impl Case {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        theme
            .motion
            .set(gfx_ui::animation::VisualTransition::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .color(theme.tokens.get_val().background);
        ctx.provide_text_style(
            self.id(),
            gfx_ui::text::TextStyle {
                family: Some(gfx_ui_shadcn::theme::FONT_FAMILY),
                font_size: Some(14.),
                line_height: Some(20.),
                color: Some(gfx_ui::Brush::Solid(theme.tokens.get_val().foreground)),
                ..Default::default()
            },
        )?;
        self.anchor
            .width(&self.width)
            .height(&self.height)
            .translate(&self.offset)
            .automation_id("anchor");
        let reference = use_combobox_anchor();
        reference.bind(ctx, self.anchor.as_mut())?;
        let state = ComboboxState::new(Some("Apple".to_owned()));
        let items = State::new(vec![
            "Apple".to_owned(),
            "Banana".to_owned(),
            "Blueberry".to_owned(),
        ]);
        self.owner
            .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))?;
        let context = self.owner.context();
        if super::bare() {
            self.input.display(gfx_ui::lib::taffy::Display::None);
            self.anchor
                .flex_direction(flex_row())
                .align_items(align_flex_start());
            self.bare_input.configure(
                ctx,
                theme,
                &context,
                gfx_ui_shadcn::input::InputProps {
                    accessible_name: "Fruit",
                    placeholder: "",
                },
            )?;
            self.bare_input
                .width(px(280.))
                .flex_grow(0.0)
                .flex_basis(gfx_ui::lib::taffy::Dimension::auto())
                .automation_id("input");
        } else {
            self.bare_input.display(gfx_ui::lib::taffy::Display::None);
            self.input.configure(
                ctx,
                theme,
                &context,
                ComboboxInputProps {
                    accessible_name: "Fruit",
                    ..Default::default()
                },
            )?;
            self.input.width(px(280.));
            self.input.editor_mut().automation_id("input");
        }
        let t = theme.clone();
        self.owner.set_content::<Body, _>(
            ctx,
            theme,
            ComboboxContentProps {
                anchor: Some(reference),
                ..Default::default()
            },
            move |content, ctx, c| {
                content.popup_mut().automation_id("content");
                let body = content.body_mut();
                body.list.configure(ctx, &t, c)?;
                let c = c.clone();
                let t = t.clone();
                body.collection = Some(ComboboxCollection::mount::<ComboboxItem>(
                    ctx,
                    body.list.body_mut(),
                    &c.clone(),
                    move |row, ctx, item| {
                        let value = item.value.get_ref().clone();
                        row.configure_collection_item(
                            ctx,
                            &t,
                            &c,
                            item,
                            Some(&StateCell::new(value == "Banana")),
                        )?;
                        row.automation_id(format!("item-{value}"));
                        Ok(())
                    },
                )?);
                Ok(())
            },
        )?;
        let width = self.width.clone();
        let height = self.height.clone();
        let resize = gfx_ui::Command::new("anchor.resize", "Resize anchor", move |_| {
            width.set(Dimension::length(360.));
            height.set(Dimension::length(84.));
            Ok(())
        });
        let offset = self.offset.clone();
        let moved = gfx_ui::Command::new("anchor.move", "Move anchor", move |_| {
            offset.set(Affine::translate((72.25, 16.5)));
            Ok(())
        });
        let width = self.width.clone();
        let height = self.height.clone();
        let offset = self.offset.clone();
        let reset = gfx_ui::Command::new("anchor.reset", "Reset anchor", move |_| {
            width.set(Dimension::length(320.));
            height.set(Dimension::length(72.));
            offset.set(Affine::IDENTITY);
            Ok(())
        });
        let id = self.id();
        self.root.on_mounted(ctx, move |e| {
            let mut ctx = e.build_context()?;
            ctx.register_command(id, &resize)?;
            ctx.register_command(id, &moved)?;
            ctx.register_command(id, &reset)?;
            Ok(())
        });
        Ok(())
    }
}
