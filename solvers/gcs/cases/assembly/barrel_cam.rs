use crate::plane::*;

pub fn state(s: &mut Plane) {
    // the groove in the drum's own frame, in three views: from above, x across and y up; from the front, x across and z up;
    // from the side, z across and y up. The pin is one point, so its three views have their coordinates in common
    let poles = [[20.0, 0.0, 15.0], [20.0, 20.0, 30.0], [0.0, 20.0, 45.0], [-20.0, 20.0, 37.5], [-20.0, 0.0, 30.0],
        [-20.0, -20.0, 20.0], [0.0, -20.0, 10.0], [20.0, -20.0, 12.5], [20.0, 0.0, 15.0]];
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let [above, front, side] = [(0, 1), (0, 2), (2, 1)].map(|(across, up)| {
        let curve = s.held_curve(Spline {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0],
            weights: vec![1.0, half, 1.0, half, 1.0, half, 1.0, half, 1.0],
        }, &poles.map(|p| (p[across], p[up])));
        s.on(curve, (poles[0][across], poles[0][up]))
    });
    s.say(VerticalPoints(above, front));
    s.say(HorizontalPoints(above, side));
    let origin = s.origin();
    let height = s.measured(DistanceY { p1: front, p2: origin, distance: 0.0 });
    s.equation(DistanceX { p1: side, p2: origin, distance: 0.0 }, height);
    // the pin is on the world's x axis, so seen from the drum it is turned back
    let way = s.line(origin, above);
    s.given(LineAngle { line: way, angle_rad: 0.0 }, |n| -n["theta"]);
    s.named("drum", move |sk| {
        let half = -sk.point_coords(above).to_angle() / 2.0;
        vec![0.0, 0.0, 0.0, half.cos(), 0.0, 0.0, half.sin()]
    });
    s.named("slide", move |sk| {
        vec![sk.point_coords(above).length(), 0.0, sk.point_coords(front).y, 1.0, 0.0, 0.0, 0.0]
    });
}
