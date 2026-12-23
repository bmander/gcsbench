use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (o, m) = (s.fixed("O"), s.fixed("M"));
    let [p, q, e, f] = ["P", "Q", "E", "F"].map(|name| s.point(name));
    let crank = s.line(m, p);
    s.say(LineLength { line: crank, length: 16.0 });
    s.given(LineAngle { line: crank, angle_rad: 0.0 }, |n| n["t"]);
    for (from, to, length) in [(o, e, 50.0), (o, f, 50.0), (p, e, 20.0), (p, f, 20.0), (q, e, 20.0), (q, f, 20.0)] {
        s.distance(from, to, length);
    }
}
