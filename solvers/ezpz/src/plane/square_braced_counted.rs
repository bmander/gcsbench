use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let (a, b, c, d) = (s.fixed("A"), s.point("B"), s.point("C"), s.point("D"));
    s.state(Constraint::Horizontal(line(a, b)));
    for (p, q) in [(a, b), (b, c), (c, d), (d, a)] {
        s.distance(p, q, 10.0);
    }
    s.distance(a, c, 14.14);
    s.distance(b, d, 14.14);
}
