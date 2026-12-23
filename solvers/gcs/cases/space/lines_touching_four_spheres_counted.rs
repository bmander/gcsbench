use crate::space::*;

pub fn state(s: &mut Space) {
    // the line by its place nearest to the origin and the way it runs from there
    let (p, q) = (s.helper(s.at("P")), s.helper(s.at("Q")));
    let line = s.line(p, q);
    s.distance(p, q, 40.0);
    let origin = s.origin();
    let foot = s.line(origin, p);
    s.say(AngleLineLine { l1: foot, l2: line, angle_rad: std::f64::consts::FRAC_PI_2 });
    for name in ["A", "B", "C", "D"] {
        let center = s.held(s.at(name));
        s.say(PointLineDistance { point: center, line, distance: 29.0 });
    }
    // it is the same line whichever way it runs
    s.named("line", move |sk| {
        let [p, q] = [p, q].map(|p| glam::DVec3::from(sk.point_position(p).expect("a point")));
        let way = (q - p) / 40.0;
        [p, way * way.x, way * way.y, way * way.z].iter().flat_map(|v| v.to_array()).collect()
    });
    s.count_solutions();
}
