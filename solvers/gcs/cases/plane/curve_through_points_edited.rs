use crate::plane::*;

pub fn state(s: &mut Plane) {
    let names = ["P0", "P1", "P2", "P3", "P4", "P5", "P6"];
    let poles = names.map(|name| s.at(name));
    let road = s.sk.add_nurbs(Spline {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0, 4.0, 4.0],
        weights: vec![],
    }, &poles);
    let pole = |index| PointRef::Control { spline: road, index };
    for (index, name) in names.into_iter().enumerate() {
        s.named_point(name, pole(index));
    }
    for (index, at) in [(0, (0.0, 0.0)), (1, (8.0, 16.0)), (5, (112.0, 20.0)), (6, (120.0, 4.0))] {
        let held = s.held(at.0, at.1);
        s.say(Coincident(pole(index), held));
    }
    let q = s.point("Q");
    s.put(q, |n| n["qx"], |n| n["qy"]);
    // the places at the parameters 1, 2 and 3
    let through = [s.held(26.0, 33.0), q, s.held(94.0, 27.0)];
    for (k, point) in through.into_iter().enumerate() {
        let at = s.sk.point_coords(point);
        let place = s.sk.add_contact(road, at);
        let mut params = s.sk.params_snapshot();
        let index = s.sk.entity_param_range(place).start;
        params[index] = k as f64 + 1.0;
        s.sk.set_params(params);
        s.sk.fix_param(index);
        s.say(Coincident(PointRef::OnCurve(place), point));
    }
}
