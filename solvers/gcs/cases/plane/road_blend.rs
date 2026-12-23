use crate::plane::*;

pub fn state(s: &mut Plane) {
    let names = ["J", "A", "B", "K"];
    let poles = names.map(|name| s.at(name));
    let road = s.sk.add_spline(3, &poles);
    let pole = |index| PointRef::Control { spline: road, index };
    for (index, name) in names.into_iter().enumerate() {
        s.named_point(name, pole(index));
    }
    for (index, end, center, radius) in [(0, PointRef::SplineStart(road), (0.0, 30.0), 30.0),
        (3, PointRef::SplineEnd(road), (2.5, 86.875), 78.125)] {
        let held = s.held(poles[index].0, poles[index].1);
        let circle = s.held_circle(center, radius);
        let place = s.on(circle, poles[index]);
        s.say(Coincident(pole(index), held));
        s.say(Coincident(place, held));
        s.say(TangentAt { a: place, b: end });
        s.say(EqualCurvatureAt { a: place, b: end });
    }
}
