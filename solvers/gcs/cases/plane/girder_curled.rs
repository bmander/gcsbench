use crate::plane::*;

pub fn state(s: &mut Plane) {
    let p: Vec<_> = (0..101).map(|i| if i == 0 { s.fixed("P0") } else { s.point(&format!("P{i}")) }).collect();
    s.say(HorizontalPoints(p[0], p[2]));
    for i in 0..100 {
        s.distance(p[i], p[i + 1], 10.0);
    }
    for i in 0..99 {
        if i % 2 == 0 {
            s.distance(p[i], p[i + 2], 10.0);
        } else {
            s.given(PointDistance { p1: p[i], p2: p[i + 2], distance: 0.0 }, |n| n["w"]);
        }
        // no triangle turns over: the joint between the two stays on its side of the way from one to the other
        let line = s.line(p[i], p[i + 2]);
        let side = s.say(PointLineDistance { point: p[i + 1], line, distance: 0.0 });
        let range = if i % 2 == 0 { (0.0, f64::INFINITY) } else { (f64::NEG_INFINITY, 0.0) };
        s.sk.set_constraint_limits(side, Some(range));
    }
}
