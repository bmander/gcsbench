use crate::space::*;

pub fn state(s: &mut Space) {
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|name| s.fixed(name));
    let (p, q) = (s.point("P"), s.point("Q"));
    for (point, from, to) in [(p, a, b), (q, c, d)] {
        let line = s.line(from, to);
        s.say(PointOnLine { point, line });
    }
    s.distance(p, q, 25.0);
    s.drag(p);
}
