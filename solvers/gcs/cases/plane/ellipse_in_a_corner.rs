use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (c, a, b) = (s.at("C"), s.at("A"), s.at("B"));
    let rim = s.sk.add_ellipse(c, a, (b.0 - c.0).hypot(b.1 - c.1));
    s.named_point("C", PointRef::Center(rim));
    s.named_point("A", PointRef::MajorEnd(rim));
    s.named_point("B", PointRef::MinorEnd(rim));
    s.say(MajorRadius { ellipse: rim, radius: 50.0 });
    s.say(MinorRadius { ellipse: rim, radius: 30.0 });
    for (name, line) in [("P", s.held_line((0.0, 0.0), (100.0, 0.0))), ("Q", s.held_line((0.0, 0.0), (0.0, 100.0)))] {
        let touch = s.on(rim, s.at(name));
        s.named_point(name, touch);
        s.say(PointOnLine { point: touch, line });
        s.say(TangentAt { a: touch, b: PointRef::LineStart(line) });
    }
    let axis = s.line(PointRef::Center(rim), PointRef::MajorEnd(rim));
    s.given(LineAngle { line: axis, angle_rad: 0.0 }, |n| n["phi"]);
}
