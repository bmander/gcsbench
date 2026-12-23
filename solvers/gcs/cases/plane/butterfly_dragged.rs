use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (o, m, a, c) = (s.fixed("O"), s.point("M"), s.point("A"), s.point("C"));
    let (b, d) = (s.point("B"), s.point("D"));
    let body = s.line(o, m);
    s.say(LineLength { line: body, length: 40.0 });
    s.distance(m, a, 30.0);
    s.distance(o, c, 32.0);
    s.distance(a, c, 28.0);
    s.say(Symmetric { p1: a, p2: b, line: body });
    s.say(Symmetric { p1: c, p2: d, line: body });
    s.drag(a);
}
