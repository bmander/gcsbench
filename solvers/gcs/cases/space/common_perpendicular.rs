use crate::space::*;

pub fn state(s: &mut Space) {
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|name| s.fixed(name));
    let (p, q) = (s.point("P"), s.point("Q"));
    let (one, two, between) = (s.line(a, b), s.line(c, d), s.line(p, q));
    s.say(PointOnLine { point: p, line: one });
    s.say(PointOnLine { point: q, line: two });
    s.say(LinePerpendicularLine(between, one));
    s.say(LinePerpendicularLine(between, two));
}
