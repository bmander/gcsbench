use crate::plane::*;

pub fn state(s: &mut Plane) {
    let poles = ["J", "A", "B", "K"].map(|name| s.at(name));
    let cable = s.sk.add_nurbs(Spline { weights: vec![1.0, 2.0, 2.0, 1.0], ..Spline::clamped(3, 4) }, &poles);
    let pole = |index| PointRef::Control { spline: cable, index };
    for (index, name) in ["J", "A", "B", "K"].into_iter().enumerate() {
        s.named_point(name, pole(index));
    }
    let (j, k) = (s.held(0.0, 0.0), s.held(60.0, 0.0));
    s.say(Coincident(pole(0), j));
    s.say(Coincident(pole(3), k));
    s.x(pole(1), 10.0);
    s.x(pole(2), 50.0);
    s.say(HorizontalPoints(pole(1), pole(2)));
    s.given(CurveLength { from: PointRef::SplineStart(cable), to: PointRef::SplineEnd(cable), length: 0.0 },
        |n| n["length"]);
}
