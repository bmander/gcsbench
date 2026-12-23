use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let w = s.number("w");
    let first = s.fixed("P0");
    s.state(Constraint::Horizontal(line(first, s.point("P2"))));
    let joints: Vec<_> = (0..101).map(|i| s.point(&format!("P{i}"))).collect();
    for i in 0..100 {
        s.distance(joints[i], joints[i + 1], 10.0);
    }
    for i in 0..99 {
        s.distance(joints[i], joints[i + 2], if i % 2 == 1 { w } else { 10.0 });
    }
}
