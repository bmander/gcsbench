use crate::sketch::{Sketch, line};
use ezpz::{Constraint, LineSide};

pub fn state(s: &mut Sketch) {
    let (a, b, c) = (s.fixed("A"), s.fixed("B"), s.fixed("C"));
    let circle = s.circle(s.point("I"), "r");
    for side in [line(a, b), line(b, c), line(c, a)] {
        s.state(Constraint::LineTangentToCircle(side, circle, LineSide::Undefined));
    }
}
