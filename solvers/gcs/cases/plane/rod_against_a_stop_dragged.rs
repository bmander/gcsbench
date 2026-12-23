use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (p, q) = (s.point("P"), s.point("Q"));
    s.y(p, 0.0);
    s.x(q, 0.0);
    s.distance(p, q, 50.0);
    let stop = s.y(q, 14.0);
    s.sk.set_constraint_limits(stop, Some((14.0, f64::INFINITY)));
    s.drag(p);
}
