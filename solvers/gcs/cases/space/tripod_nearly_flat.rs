use crate::space::*;

pub fn state(s: &mut Space) {
    let p = s.point("P");
    for (foot, leg) in [("A", "l1"), ("B", "l2"), ("C", "l3")] {
        let foot = s.fixed(foot);
        s.given(PointDistance { p1: foot, p2: p, distance: 0.0 }, move |n| n[leg]);
    }
}
