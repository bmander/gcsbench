use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, d, b, c) = (s.fixed("A"), s.fixed("D"), s.point("B"), s.point("C"));
    let crank = s.line(a, b);
    s.say(LineLength { line: crank, length: 10.0 });
    s.distance(b, c, 35.0);
    s.distance(d, c, 15.005);
    s.given(LineAngle { line: crank, angle_rad: 0.0 }, |n| n["t"]);
}
