use super::*;
use gfx_ui::testing::with_build_context;
#[test]
fn pointer_uses_the_actual_inverse_transform_preserves_grab_offset_and_clamps_both_axes() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let pointer = Pointer::new(ctx, root.id()).unwrap();
        let transform = Affine::translate((40., 60.)) * Affine::scale(2.);
        pointer.geometry.set(Some(Geometry {
            inverse: transform.inverse(),
            size: (100., 200.),
            half: (6., 6.),
        }));
        assert_eq!(pointer.point((140., 260.)).unwrap(), Some((0.5, 0.5)));
        pointer.offset.set((5., 10.));
        assert_eq!(pointer.point((150., 280.)).unwrap(), Some((0.5, 0.5)));
        assert_eq!(pointer.point((-1000., 2000.)).unwrap(), Some((0., 0.)));
        assert_eq!(pointer.point((2000., -1000.)).unwrap(), Some((1., 1.)));
        assert!(pointer.point((f32::NAN, 0.)).is_err());
        pointer.geometry.set(None);
        assert_eq!(pointer.point((10., 10.)).unwrap(), None);
    });
}
