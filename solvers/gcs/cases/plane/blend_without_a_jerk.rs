use crate::plane::*;

pub fn state(s: &mut Plane) {
    let poles = ["J", "A", "B", "C", "D", "K"].map(|name| s.at(name));
    let blend = s.sk.add_spline(5, &poles);
    for (index, name) in ["J", "A", "B", "C", "D", "K"].into_iter().enumerate() {
        s.named_point(name, PointRef::Control { spline: blend, index });
    }
    let pole = |index| PointRef::Control { spline: blend, index };
    let straight = s.held_line((-60.0, 0.0), (0.0, 0.0));
    let round = s.held_circle((35.0, 105.0), 100.0);
    let on_round = s.on(round, (115.0, 45.0));
    let (j, k) = (s.held(0.0, 0.0), s.held(115.0, 45.0));
    s.say(Coincident(on_round, k));
    s.say(Coincident(pole(0), j));
    s.say(Coincident(pole(5), k));
    s.distance(pole(0), pole(1), 20.0);
    s.distance(pole(4), pole(5), 20.0);
    for (a, b) in [(PointRef::LineEnd(straight), PointRef::SplineStart(blend)), (on_round, PointRef::SplineEnd(blend))] {
        s.say(TangentAt { a, b });
        s.say(EqualCurvatureAt { a, b });
        s.say(EqualCurvatureRateAt { a, b });
    }
}
