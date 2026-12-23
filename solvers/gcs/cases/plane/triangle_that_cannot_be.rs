use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b, c) = (s.fixed("A"), s.point("B"), s.point("C"));
    s.say(HorizontalPoints(a, b));
    s.distance(a, b, 100.0);
    s.distance(b, c, 59.0);
    s.distance(c, a, 40.0);
    s.count();
}
