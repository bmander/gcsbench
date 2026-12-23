use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b, c) = (s.fixed("A"), s.fixed("B"), s.point("C"));
    s.distance(a, c, 6.0);
    s.distance(c, b, 4.0);
    s.count();
}
