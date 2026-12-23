use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b, c) = (s.fixed("A"), s.point("B"), s.point("C"));
    s.say(HorizontalPoints(a, b));
    s.distance(a, b, 14.0);
    s.distance(a, c, 13.0);
    s.distance(b, c, 15.0);
}
