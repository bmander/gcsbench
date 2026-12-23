use crate::sketch::{Sketch, line};
use ezpz::{CircleSide, Constraint, LineSide};

pub fn state(s: &mut Sketch) {
    let (a, b, c) = (s.fixed("A"), s.fixed("B"), s.fixed("C"));
    let [p, q, r] = [("P", "r1"), ("Q", "r2"), ("R", "r3")].map(|(center, r)| s.circle(s.point(center), r));
    for (side, circles) in [(line(a, b), [p, q]), (line(b, c), [q, r]), (line(c, a), [r, p])] {
        for circle in circles {
            s.state(Constraint::LineTangentToCircle(side, circle, LineSide::Left));
        }
        let [one, other] = circles;
        s.state(Constraint::CircleTangentToCircle(one, other, CircleSide::Exterior));
    }
}
