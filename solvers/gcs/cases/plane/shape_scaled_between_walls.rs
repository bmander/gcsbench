use crate::plane::*;

pub fn state(s: &mut Plane) {
    // proportions and angles as drawn, measured from the side AB
    let drawn = [("A", (0.0, 0.0)), ("B", (4.0, 1.0)), ("C", (3.0, 4.0)), ("D", (-1.0, 3.0)), ("E", (2.0, 2.0f64))];
    let p = drawn.map(|(name, _)| s.point(name));
    let base = s.line(p[0], p[1]);
    let of = |k: usize| glam::DVec2::from(drawn[k].1);
    for k in 2..5 {
        let line = s.line(p[0], p[k]);
        s.say(Angle { l1: base, l2: line, angle_rad: of(1).angle_to(of(k)) });
        s.say(LengthRatio { l1: line, l2: base, ratio: of(k).length() / of(1).length() });
    }
    s.y(p[0], 0.0);
    s.x(p[3], 0.0);
    let ceiling = s.held_line((0.0, 90.0), (100.0, 70.0));
    s.say(PointOnLine { point: p[2], line: ceiling });
    let origin = s.origin();
    s.given(DistanceX { p1: p[1], p2: origin, distance: 0.0 }, |n| n["d"]);
}
