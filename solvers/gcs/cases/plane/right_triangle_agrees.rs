use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b, c) = (s.fixed("A"), s.point("B"), s.point("C"));
    let (ab, bc) = (s.line(a, b), s.line(b, c));
    s.say(Horizontal(ab));
    s.say(LineLength { line: ab, length: 3.0 });
    s.say(LineLength { line: bc, length: 4.0 });
    s.distance(a, c, 5.0);
    s.say(Perpendicular(ab, bc));
    s.count();
}
