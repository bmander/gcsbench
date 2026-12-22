use crate::sketch::{Sketch, line};
use ezpz::Constraint;
use ezpz::datatypes::AngleKind;

pub fn state(s: &mut Sketch) {
    let (a, b, c) = (s.fixed("A"), s.point("B"), s.point("C"));
    s.state(Constraint::Horizontal(line(a, b)));
    s.distance(a, b, 3.0);
    s.distance(b, c, 4.0);
    s.distance(a, c, 5.0);
    s.state(Constraint::LinesAtAngle(line(a, b), line(b, c), AngleKind::Perpendicular));
}
