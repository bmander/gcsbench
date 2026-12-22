use crate::sketch::Sketch;
use ezpz::Constraint;
use ezpz::datatypes::{Angle, AngleKind};

pub fn state(s: &mut Sketch) {
    let (o, m) = (s.fixed("O"), s.fixed("M"));
    let (p, q, e, f) = (s.point("P"), s.point("Q"), s.point("E"), s.point("F"));
    s.distance(m, p, 16.0);
    // from the way back to O, half a turn from the x axis
    let t = AngleKind::Other(Angle::from_radians(s.number("t") - std::f64::consts::PI));
    s.state(Constraint::PointsAtAngle(m, o, p, t));
    for (a, b, d) in [(o, e, 50.0), (o, f, 50.0), (p, e, 20.0), (p, f, 20.0), (q, e, 20.0), (q, f, 20.0)] {
        s.distance(a, b, d);
    }
}
