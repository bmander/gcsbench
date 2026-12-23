use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b, o, t, u) = (s.fixed("A"), s.fixed("B"), s.point("O"), s.point("T"), s.point("S"));
    s.x(o, 0.0);
    let (right, left) = (s.line(b, t), s.line(a, u));
    s.say(LineAngle { line: right, angle_rad: 0.96f64.atan2(-0.28) });
    s.say(LineAngle { line: left, angle_rad: 0.96f64.atan2(0.28) });
    let (center, end) = (s.sk.point_coords(o), s.sk.point_coords(t));
    let from = (end - center).to_angle();
    let top = s.sk.add_arc(center.x, center.y, center.distance(end), from, std::f64::consts::PI - from);
    s.say(Coincident(PointRef::Center(top), o));
    s.say(Coincident(PointRef::ArcStart(top), t));
    s.say(Coincident(PointRef::ArcEnd(top), u));
    s.say(TangentAt { a: PointRef::ArcStart(top), b: PointRef::LineEnd(right) });
    s.say(TangentAt { a: PointRef::ArcEnd(top), b: PointRef::LineEnd(left) });
    // the area: a trapezoid, and what the arc cuts off above it
    let origin = s.origin();
    let half = s.measured(DistanceX { p1: t, p2: origin, distance: 0.0 });
    let height = s.measured(DistanceY { p1: t, p2: origin, distance: 0.0 });
    let radius = s.measured(Radius { circle: top, radius: 0.0 });
    let sweep = s.measured(ArcAngle { arc: top, angle_rad: 0.0 });
    let whole = (30.0 + half) * height + radius.powi(2) * (sweep.clone() - sweep.sin()) / 2.0;
    let area = s.sk.add_variable(0.0);
    s.given(VariableValue { variable: area, value: 0.0 }, |n| n["area"]);
    s.equation(VariableValue { variable: area, value: 0.0 }, whole);
}
