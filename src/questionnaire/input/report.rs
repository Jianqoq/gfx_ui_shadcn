//! The browser owns reportValidity's transient message. Keep its native equivalent
//! outside the question's flow and separate from the authored QuestionnaireError.
use super::QuestionnaireInput;
use crate::{
    questionnaire::parts::paint,
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{Display, LengthPercentageAuto},
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    semantics::SemanticRole,
    text::TextWeight,
    var::{DerivedCell, StateCell},
};

const GAP: f32 = 8.;

impl QuestionnaireInput {
    pub(super) fn initialize_report(&mut self) {
        self.report.set_pointer_events(PointerEvents::None);
        self.report
            .visible(false)
            .position(absolute())
            .inset_left(px(0.))
            .margin_top(px(GAP))
            .margin_bottom(px(GAP))
            .width(pct(100.))
            .flex_direction(flex_row())
            .justify_content(justify_center());
        self.bubble
            .semantic_role(SemanticRole::Alert)
            .max_width(pct(100.))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(10.))
            .pad_left(px(10.))
            .pad_right(px(14.))
            .pad_top(px(10.))
            .pad_bottom(px(10.))
            .border_widths(BorderWidths::all(1.))
            .border_radius(BorderRadius::all(5.))
            .shadow(
                RectShadow::new(0., 2., 5.).outer(),
                alpha(Color::BLACK, 0.18),
            );
        self.sign
            .width(px(20.))
            .height(px(20.))
            .flex_shrink(0.)
            .align_items(align_center())
            .justify_content(justify_center())
            .border_radius(BorderRadius::all(3.))
            .color(Color::rgb(226, 90, 34));
        self.mark
            .text("!".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.)
            .line_height(20.)
            .weight(TextWeight::BOLD)
            .color(Color::WHITE);
        self.reason
            .min_width(px(0.))
            .family(FONT_FAMILY)
            .font_size(13.)
            .line_height(18.);
        self.sign.exclude_from_semantics();
        self.mark.exclude_from_semantics();
        self.reason.exclude_from_semantics();
    }

    pub(super) fn bind_report(
        &mut self,
        theme: &Theme,
        report: StateCell<Option<&'static str>>,
    ) -> gfx_ui::errors::Result<DerivedCell<bool>> {
        let editor = self
            .root
            .root
            .editor_ref()
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("QuestionnaireInput editor has retired"))?;
        let focused = editor.focused.clone();
        let dismiss = report.clone();
        self.bindings.watch(&focused, move |active| {
            if !active {
                dismiss.set_if_changed(None);
            }
        });
        let message = report.clone();
        let shown = self
            .bindings
            .cell([message.dependency(), focused.dependency()], move || {
                focused.get_val() && message.get_val().is_some()
            });
        let display = shown.clone();
        let edge = |above: bool| {
            let flip = self.above.clone();
            self.bindings.cell([flip.dependency()], move || {
                if above == flip.get_val() {
                    LengthPercentageAuto::percent(1.)
                } else {
                    LengthPercentageAuto::auto()
                }
            })
        };
        self.report
            .inset_top(&edge(false))
            .inset_bottom(&edge(true))
            .display(&self.bindings.cell([display.dependency()], move || {
                if display.get_val() {
                    Display::Flex
                } else {
                    Display::None
                }
            }))
            .visible(&shown);
        self.bubble
            .color(paint(theme, &self.bindings, |t| t.popover))
            .border_color(paint(theme, &self.bindings, |t| t.border));
        let semantics = self.bubble.semantics_handle();
        self.bindings.watch(&report, move |message| {
            semantics.set_name(message.unwrap_or_default());
        });
        self.reason
            .text(self.bindings.value([report.dependency()], move || {
                report.get_val().unwrap_or_default().to_owned()
            }))
            .color(paint(theme, &self.bindings, |t| t.popover_foreground));
        Ok(shown)
    }

    pub(super) fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        if self.report.get_visible().is_visible()
            && let Some((_, height)) = ctx.viewport_size()
        {
            let anchor = self.root.get_base().world_bounds();
            let below = height as f64 - anchor.y1;
            let needed = self.bubble.get_base().get_size().1.max(42.) + GAP;
            self.above
                .set_if_changed(below < needed as f64 && anchor.y0 > below);
        }
        Ok(())
    }
}
