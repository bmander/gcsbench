use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, d, b, c) = (s.fixed("A"), s.fixed("D"), s.point("B"), s.point("C"));
    s.distance(a, b, 10.0);
    s.distance(b, c, 35.0);
    s.distance(d, c, 25.0);
    s.count();
}
