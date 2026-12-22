use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let (a, b) = (s.fixed("A"), s.point("B"));
    let (c, d, e) = (s.point("C"), s.point("D"), s.point("E"));
    s.state(Constraint::Horizontal(line(a, b)));
    s.distance(a, b, s.number("w"));
    for (p, q) in [(a, c), (b, c), (c, d), (b, d), (d, e), (b, e)] {
        s.distance(p, q, 10.0);
    }
}
