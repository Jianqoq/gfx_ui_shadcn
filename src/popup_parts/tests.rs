use super::*;
mod structure;
use gfx_ui::{elements::Rect, layout::StyleExt, testing::with_build_context};
fn part(ctx: &mut BuildContext, kind: Kind) -> (Box<Rect>, Part) {
    let root = Rect::build(ctx).unwrap();
    let part = Part::new(ctx, root.as_ref(), kind).unwrap();
    (root, part)
}
#[test]
fn hidden_media_counts_through_wrappers_and_reparenting_removal_resets_all_dependent_facts() {
    with_build_context(|ctx| {
        let (content, c) = part(ctx, Kind::Content);
        let (header, h) = part(ctx, Kind::Header);
        let (title, t) = part(ctx, Kind::Title);
        let (mut media, m) = part(ctx, Kind::Media);
        let wrapper = Rect::build(ctx).unwrap();
        let presentation = StateCell::new(Presentation::Alert { small: false });
        let viewport = StateCell::new((960.0, 720.0));
        bind_content(&c, &presentation, &viewport);
        ctx.tree.set_children(content.id(), &[header.id()]).unwrap();
        ctx.tree
            .set_children(header.id(), &[title.id(), wrapper.id()])
            .unwrap();
        ctx.tree.set_children(wrapper.id(), &[media.id()]).unwrap();
        media.visible(false);
        h.prepare(ctx).unwrap();
        assert!(h.facts().get_val().media);
        assert!(t.facts().get_val().content_media);
        assert!(m.facts().get_val().grouped);
        assert!(t.facts().get_val().wide);
        presentation.set(Presentation::Alert { small: true });
        t.prepare(ctx).unwrap();
        assert!(t.facts().get_val().small);
        viewport.set((639.0, 720.0));
        t.prepare(ctx).unwrap();
        assert!(!t.facts().get_val().wide);
        ctx.tree.set_children(wrapper.id(), &[]).unwrap();
        t.prepare(ctx).unwrap();
        assert!(!h.facts().get_val().media);
        assert!(!t.facts().get_val().content_media);
        assert!(!m.facts().get_val().grouped);
    });
}
#[test]
fn nested_popup_is_a_physical_selector_boundary_for_groups_and_media() {
    with_build_context(|ctx| {
        let (outer, o) = part(ctx, Kind::Content);
        let (inner, i) = part(ctx, Kind::Content);
        let (header, h) = part(ctx, Kind::Header);
        let (title, t) = part(ctx, Kind::Title);
        let (media, _media_part) = part(ctx, Kind::Media);
        bind_content(
            &o,
            &StateCell::new(Presentation::Alert { small: true }),
            &StateCell::new((480.0, 720.0)),
        );
        bind_content(
            &i,
            &StateCell::new(Presentation::Alert { small: false }),
            &StateCell::new((960.0, 720.0)),
        );
        ctx.tree.set_children(outer.id(), &[inner.id()]).unwrap();
        ctx.tree.set_children(inner.id(), &[header.id()]).unwrap();
        ctx.tree
            .set_children(header.id(), &[title.id(), media.id()])
            .unwrap();
        t.prepare(ctx).unwrap();
        let facts = t.facts().get_val();
        assert!(facts.grouped && facts.wide && facts.content_media && !facts.small);
        assert!(h.facts().get_val().media);
        assert!(i.facts().get_val().content_media);
        assert!(!o.facts().get_val().content_media);
        // A non-alert popup must also stop an enclosing AlertDialog group selector.
        i.bindings.clear();
        bind_content(
            &i,
            &StateCell::new(Presentation::Dialog),
            &StateCell::new((960.0, 720.0)),
        );
        t.prepare(ctx).unwrap();
        assert!(!t.facts().get_val().grouped);
        assert!(!t.facts().get_val().small);
    });
}
#[test]
fn ungrouped_parts_follow_their_own_viewport_without_inventing_a_content_size() {
    with_build_context(|ctx| {
        let (_root, p) = part(ctx, Kind::Footer);
        let width = StateCell::new(640.0);
        bind_part(&p, &width);
        p.prepare(ctx).unwrap();
        let facts = p.facts().get_val();
        assert!(facts.wide && !facts.grouped && !facts.small);
        width.set(639.0);
        p.prepare(ctx).unwrap();
        assert!(!p.facts().get_val().wide);
    });
}

#[test]
fn control_state_does_not_invalidate_the_popup_slot_index() {
    use crate::data::{Attributes, DataAttributes};
    use gfx_ui::var::State;

    with_build_context(|ctx| {
        let (header, part) = part(ctx, Kind::Header);
        let child = DataAttributes::<Rect>::build(ctx).unwrap();
        ctx.tree.set_children(header.id(), &[child.id()]).unwrap();
        let source = State::new(Attributes::default());
        child.configure(ctx, &source).unwrap();
        part.prepare(ctx).unwrap();
        let index = part.reading();
        let original = index.prepared_revision().unwrap();
        source.set(Attributes::default().with("pressed", ""));
        part.prepare(ctx).unwrap();
        assert!(index.prepared_revision() == Some(original));
        source.set(Attributes::default().with("slot", "alert-dialog-media"));
        part.prepare(ctx).unwrap();
        assert!(index.prepared_revision() != Some(original));
        assert!(part.facts().get_val().media);
        let marked = index.prepared_revision();
        source.set(
            Attributes::default()
                .with("slot", "alert-dialog-media")
                .with("disabled", ""),
        );
        part.prepare(ctx).unwrap();
        assert!(index.prepared_revision() == marked);
    })
}
