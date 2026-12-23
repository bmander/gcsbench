use crate::plane::*;

pub fn state(s: &mut Plane) {
    let p = s.point("P");
    for x in [0.0, 30.0] {
        let post = s.held(x, 0.0);
        let apart = s.distance(p, post, 25.0);
        s.sk.set_constraint_limits(apart, Some((25.0, f64::INFINITY)));
    }
    s.drag(p);
}
