use crate::sketch::{Sketch, line};
use ezpz::Constraint;

/// ezpz has no conics. A line touches one where a focus and its mirror image in the line are seen as a mirror
/// would show them: the image is on the directrix, square below the point, for the parabola; for the
/// hyperbola it is as far from the other focus as the difference of the distances, and on the way to the point.
pub fn state(s: &mut Sketch) {
    let (p, q) = (s.point("P"), s.point("Q"));
    let mut held = |name, [x, y]: [f64; 2]| {
        let at = s.helper(name, [x, y]);
        s.state(Constraint::Fixed(at.id_x(), x));
        s.state(Constraint::Fixed(at.id_y(), y));
        at
    };
    let (focus, far, near) = (held("F", [0.0, 10.0]), held("G", [10.0, 37.875]), held("H", [50.0, 37.875]));
    let below = s.helper("F'", [18.0, -10.0]);
    s.state(Constraint::Fixed(below.id_y(), -10.0));
    s.state(Constraint::Vertical(line(p, below)));
    s.state(Constraint::Symmetric(line(p, q), focus, below));
    let image = s.helper("H'", [42.0, 40.0]);
    s.state(Constraint::Symmetric(line(p, q), near, image));
    s.distance(far, image, 32.0);
    s.state(Constraint::PointLineDistance(q, line(far, image), 0.0));
}
