use crate::plane::*;

pub fn state(s: &mut Plane) {
    let cam = s.held_curve(Spline {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 6.0, 6.0, 6.0],
        weights: vec![1.0, 1.0, 1.0, 1.5, 1.0, 1.0, 0.5, 1.0, 1.0],
    }, &[(40.0, 0.0), (40.0, 16.0), (24.0, 36.0), (-10.0, 38.0), (-34.0, 14.0), (-28.0, -20.0), (4.0, -36.0),
        (40.0, -16.0), (40.0, 0.0)]);
    let (o, f) = (s.origin(), s.point("F"));
    let t = s.on(cam, s.at("T"));
    s.named_point("T", t);
    let (arm, out) = (s.line(o, f), s.line(t, f));
    s.say(NormalAt { a: t, b: PointRef::LineStart(out) });
    s.say(LineLength { line: out, length: 8.0 });
    s.given(LineAngle { line: arm, angle_rad: 0.0 }, |n| n["theta"]);
}
