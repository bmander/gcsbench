use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let (a, b, c) = (s.fixed("A"), s.point("B"), s.point("C"));
    s.state(Constraint::Horizontal(line(a, b)));
    s.distance(a, b, 100.0);
    s.distance(b, c, 59.0);
    s.distance(c, a, 40.0);
}
