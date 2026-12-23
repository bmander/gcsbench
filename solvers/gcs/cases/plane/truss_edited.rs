use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b, c, d, e) = (s.fixed("A"), s.point("B"), s.point("C"), s.point("D"), s.point("E"));
    s.say(HorizontalPoints(a, b));
    s.given(PointDistance { p1: a, p2: b, distance: 0.0 }, |n| n["w"]);
    for (p, q) in [(a, c), (b, c), (c, d), (b, d), (d, e), (b, e)] {
        s.distance(p, q, 10.0);
    }
}
