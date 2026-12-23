use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (o, b, c) = (s.point("O"), s.point("B"), s.point("C"));
    let (center, end) = (s.sk.point_coords(o), s.sk.point_coords(b));
    let bent = s.sk.add_arc(center.x, center.y, center.y, -std::f64::consts::FRAC_PI_2, (end - center).to_angle());
    let (origin, axis) = (s.origin(), s.held_line((0.0, 0.0), (100.0, 0.0)));
    s.say(Coincident(PointRef::Center(bent), o));
    s.say(Coincident(PointRef::ArcStart(bent), origin));
    s.say(Coincident(PointRef::ArcEnd(bent), b));
    s.say(TangentAt { a: PointRef::ArcStart(bent), b: PointRef::LineStart(axis) });
    let straight = s.line(b, c);
    s.say(TangentAt { a: PointRef::ArcEnd(bent), b: PointRef::LineStart(straight) });
    let half = s.measured(LineLength { line: straight, length: 0.0 });
    s.equation(CurveLength { from: PointRef::ArcStart(bent), to: PointRef::ArcEnd(bent), length: 0.0 }, half);
    s.put(c, |n| n["cx"], |n| n["cy"]);
}
