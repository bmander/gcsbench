use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (c, a, b) = (s.at("C"), s.at("A"), s.at("B"));
    let rim = s.sk.add_ellipse(c, a, (b.0 - c.0).hypot(b.1 - c.1));
    s.named_point("C", PointRef::Center(rim));
    s.named_point("A", PointRef::MajorEnd(rim));
    s.named_point("B", PointRef::MinorEnd(rim));
    let corners = [(4.0, -37.0), (52.0, -1.0), (70.0, 50.0), (-20.0, 45.0), (-50.0, -40.0)];
    for i in 0..5 {
        let (from, to): ((f64, f64), (f64, f64)) = (corners[i], corners[(i + 1) % 5]);
        let side = s.held_line(from, to);
        let touch = s.on(rim, ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0));
        s.say(PointOnLine { point: touch, line: side });
        s.say(TangentAt { a: touch, b: PointRef::LineStart(side) });
    }
}
