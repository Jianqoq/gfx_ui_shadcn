use crate::{
    bindings::Bindings,
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::Text,
    macros::component,
    semantics::SemanticRole,
    text::TextWeight,
    var::StateCell,
};
#[component(hierarchy:root,initialize:initialize)]
pub struct Label {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Label {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, text: &str, disabled: Option<&StateCell<bool>>) {
        self.bindings.clear();
        let t = theme.tokens.clone();
        let disabled = disabled.cloned().unwrap_or_else(|| StateCell::new(false));
        self.root
            .text(text.to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(14.0)
            .weight(TextWeight::MEDIUM)
            .semantic_role(SemanticRole::Label)
            .accessible_name(text)
            .color(
                self.bindings
                    .value([t.dependency(), disabled.dependency()], move || {
                        Brush::Solid(alpha(
                            t.get_val().foreground,
                            if disabled.get_val() { 0.5 } else { 1.0 },
                        ))
                    }),
            );
    }
}
