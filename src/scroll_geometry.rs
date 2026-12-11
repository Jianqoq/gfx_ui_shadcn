pub(crate) mod fling;
pub(crate) mod touch;

/// CSS scrollIntoView(block: nearest), with the supplied scrollport excluding scroll padding.
pub(crate) fn nearest_scroll_offset(start: f64, extent: f64, offset: f64, height: f64) -> f64 {
    let end = start + extent;
    if start < offset && end > offset + height {
        offset
    } else if start < offset {
        if extent <= height {
            start
        } else {
            end - height
        }
    } else if end > offset + height {
        if extent >= height {
            start
        } else {
            end - height
        }
    } else {
        offset
    }
}
