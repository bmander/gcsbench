use crate::space::*;

pub fn state(s: &mut Space) {
    let [a, b, c, d, e, f, g, h] = ["A", "B", "C", "D", "E", "F", "G", "H"].map(|name| s.fixed(name));
    let [p, q, r, t] = ["P", "Q", "R", "S"].map(|name| s.point(name));
    for (point, from, to) in [(p, a, b), (q, c, d), (r, e, f), (t, g, h), (r, p, q), (t, p, q)] {
        let line = s.line(from, to);
        s.say(PointOnLine { point, line });
    }
}
