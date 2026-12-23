use crate::sketch::Sketch;
use ezpz::Constraint;
use ezpz::datatypes::{Angle, AngleKind};
use std::f64::consts::PI;

pub fn state(s: &mut Sketch) {
    let (o, b) = (s.fixed("O"), s.fixed("B"));
    let [a, c, d, e, f, g] = ["A", "C", "D", "E", "F", "G"].map(|p| s.point(p));
    for (p, q, rod) in [(o, a, 15.0), (b, c, 41.5), (a, c, 50.0), (a, d, 61.9), (b, d, 39.3), (b, e, 40.1),
                        (c, e, 55.8), (d, f, 36.7), (e, f, 39.4), (d, g, 49.0), (f, g, 65.7)] {
        s.distance(p, q, rod);
    }
    // from the way to B, which stands at half a turn and a little more
    let ob = PI + (7.8f64 / 38.0).atan();
    s.state(Constraint::PointsAtAngle(o, b, a, AngleKind::Other(Angle::from_radians(s.number("t") - ob))));
}
