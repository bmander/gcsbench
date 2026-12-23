use crate::space::*;

pub fn state(s: &mut Space) {
    let [a, b, c] = ["A", "B", "C"].map(|name| s.fixed(name));
    let [p, q, r] = ["P", "Q", "R"].map(|name| s.point(name));
    for (from, to) in [(p, q), (q, r), (r, p)] {
        s.distance(from, to, 6.0 * 3f64.sqrt());
    }
    for (p1, p2, leg) in [(a, p, "l1"), (b, p, "l2"), (b, q, "l3"), (c, q, "l4"), (c, r, "l5"), (a, r, "l6")] {
        s.given(PointDistance { p1, p2, distance: 0.0 }, move |n| n[leg]);
    }
}
