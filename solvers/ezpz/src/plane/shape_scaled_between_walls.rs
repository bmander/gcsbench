use crate::sketch::{Sketch, line};
use ezpz::Constraint;
use ezpz::datatypes::{Angle, AngleKind};

const SHAPE: [(&str, f64, f64); 3] = [("C", 3.0, 4.0), ("D", -1.0, 3.0), ("E", 2.0, 2.0)];

/// The shape is triangles on the side AB, each held by its angles there.
pub fn state(s: &mut Sketch) {
    let (a, b) = (s.point("A"), s.point("B"));
    for (name, x, y) in SHAPE {
        let p = s.point(name);
        let at_a = f64::atan2(y, x) - f64::atan2(1.0, 4.0);
        let at_b = f64::atan2(y - 1.0, x - 4.0) - f64::atan2(-1.0, -4.0);
        s.state(Constraint::PointsAtAngle(a, b, p, AngleKind::Other(Angle::from_radians(at_a))));
        s.state(Constraint::PointsAtAngle(b, a, p, AngleKind::Other(Angle::from_radians(at_b))));
    }
    s.state(Constraint::Fixed(a.id_y(), 0.0));
    s.state(Constraint::Fixed(b.id_x(), s.number("d")));
    s.state(Constraint::Fixed(s.point("D").id_x(), 0.0));
    let ceiling = [("left", 0.0, 90.0), ("right", 100.0, 70.0)].map(|(name, x, y)| {
        let p = s.helper(name, [x, y]);
        s.state(Constraint::Fixed(p.id_x(), x));
        s.state(Constraint::Fixed(p.id_y(), y));
        p
    });
    s.state(Constraint::PointLineDistance(s.point("C"), line(ceiling[0], ceiling[1]), 0.0));
}
