use crate::plane::*;

pub fn state(s: &mut Plane) {
    let c1 = ring(s);
    let o = s.origin();
    let way = s.line(o, c1);
    s.given(LineAngle { line: way, angle_rad: 0.0 }, |n| n["t"]);
}

/// Six circles between two, each touching both and the next. Gives the first's center.
pub fn ring(s: &mut Plane) -> PointRef {
    let (o, q) = (s.fixed("O"), s.fixed("Q"));
    let (inner, outer) = (s.sized(o, 10.0), s.sized(q, 36.0));
    let centers = [1, 2, 3, 4, 5, 6].map(|i| s.point(&format!("C{i}")));
    let circles = [0, 1, 2, 3, 4, 5].map(|i| s.found(centers[i], &format!("r{}", i + 1)));
    for i in 0..6 {
        s.touch(inner, circles[i]);
        s.say(CircleCircleTangent { c1: outer, c2: circles[i], external: false });
        s.touch(circles[i], circles[(i + 1) % 6]);
    }
    centers[0]
}
