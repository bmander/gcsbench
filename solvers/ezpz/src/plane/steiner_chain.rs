use crate::sketch::Sketch;
use ezpz::datatypes::inputs::DatumPoint;
use ezpz::datatypes::{Angle, AngleKind};
use ezpz::{CircleSide, Constraint};

/// The six circles between the two, each touching both and the next.
pub fn ring(s: &mut Sketch) -> (DatumPoint, DatumPoint) {
    let (o, q) = (s.fixed("O"), s.fixed("Q"));
    let (inner, outer) = (s.given_circle(o, 10.0), s.given_circle(q, 36.0));
    let ring = [1, 2, 3, 4, 5, 6].map(|n| s.circle(s.point(&format!("C{n}")), &format!("r{n}")));
    for (n, &circle) in ring.iter().enumerate() {
        s.state(Constraint::CircleTangentToCircle(circle, inner, CircleSide::Exterior));
        s.state(Constraint::CircleTangentToCircle(circle, outer, CircleSide::Interior));
        s.state(Constraint::CircleTangentToCircle(circle, ring[(n + 1) % 6], CircleSide::Exterior));
    }
    (o, q)
}

pub fn state(s: &mut Sketch) {
    let (o, q) = ring(s);
    let t = AngleKind::Other(Angle::from_radians(s.number("t")));
    s.state(Constraint::PointsAtAngle(o, q, s.point("C1"), t));
}
