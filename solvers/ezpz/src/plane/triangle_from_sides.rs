use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let (a, b, c) = (s.fixed("A"), s.point("B"), s.point("C"));
    s.state(Constraint::Horizontal(line(a, b)));
    s.distance(a, b, 14.0);
    s.distance(a, c, 13.0);
    s.distance(b, c, 15.0);
}
