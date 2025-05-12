//! The gnomon plate.
//!
//! The usual gnomon is a flat plate set upright along the substyle, with
//! its top edge the polar style. In the plate's own plane it is a right
//! triangle: the base along the substyle from the centre of the dial to the
//! foot, the upright at the foot as high as the nodus, and the edge rising
//! at the style height. When the centre lies off the face the plate is cut
//! where the substyle leaves it, and on a polar dial, whose style runs
//! parallel to the face, it is a strip of even height.
//!
//! Plate coordinates run `x` along the base from the end of the plate at
//! the edge of the face or the centre, and `y` up from the face.

use crate::geom::Vec2;
use crate::hours::Segment;
use crate::spec::Design;

/// A gnomon plate laid flat for cutting.
#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    /// Degrees between the style edge and the face.
    pub style_height: f64,
    /// The corners of the plate in plate coordinates, the base first.
    pub corners: Vec<Vec2>,
    /// Where the base starts on the face, and where it ends, at the foot.
    pub base: Segment,
    /// Whether the plate was cut short at the edge of the face rather than
    /// running to the centre of the dial.
    pub cut: bool,
}

/// The plate for a design's gnomon.
pub fn plate(design: &Design) -> Plate {
    let dial = design.dial();
    let pol = dial.polar();
    let foot = dial.gnomon.foot;
    let h = dial.gnomon.height;
    let heading = pol.substyle.to_radians();
    let along = Vec2::new(heading.cos(), heading.sin());
    // the base runs back from the foot towards the centre, against the way
    // the style leans
    let (lo, hi) = design.face.bounds();
    let far = (hi.x - lo.x) + (hi.y - lo.y) + foot.dist(lo) + foot.dist(hi);
    let back = Segment {
        a: foot,
        b: foot - along * far,
    };
    let edge = design
        .face
        .clip_segment(back)
        .first()
        .map(|s| s.b)
        .unwrap_or(foot);
    match dial.centre() {
        Some(c) => {
            let full = c.dist(foot);
            let to_edge = edge.dist(foot);
            let (start, cut) = if to_edge + 1e-9 < full {
                (edge, true)
            } else {
                (c, false)
            };
            let b = start.dist(foot);
            // the edge rises from the centre, so it stands this high where
            // the plate is cut
            let rise = h * (full - b) / full;
            let mut corners = vec![Vec2::new(0.0, 0.0), Vec2::new(b, 0.0), Vec2::new(b, h)];
            if cut {
                corners.push(Vec2::new(0.0, rise));
            }
            Plate {
                style_height: pol.style_height,
                corners,
                base: Segment { a: start, b: foot },
                cut,
            }
        }
        None => {
            let b = edge.dist(foot);
            Plate {
                style_height: pol.style_height,
                corners: vec![
                    Vec2::new(0.0, 0.0),
                    Vec2::new(b, 0.0),
                    Vec2::new(b, h),
                    Vec2::new(0.0, h),
                ],
                base: Segment { a: edge, b: foot },
                cut: true,
            }
        }
    }
}
