use crate::sketch::Sketch;
use ezpz::Constraint;
use ezpz::datatypes::{Angle, AngleKind};

pub fn state(s: &mut Sketch) {
    let (a, d) = (s.fixed("A"), s.fixed("D"));
    let (b, c) = (s.point("B"), s.point("C"));
    s.distance(a, b, 10.0);
    s.distance(b, c, 35.0);
    s.distance(d, c, 15.005);
    let t = AngleKind::Other(Angle::from_radians(s.number("t")));
    s.state(Constraint::PointsAtAngle(a, d, b, t));
}
