use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (o, b) = (s.fixed("O"), s.fixed("B"));
    let [a, c, d, e, f, g] = ["A", "C", "D", "E", "F", "G"].map(|name| s.point(name));
    let crank = s.line(o, a);
    s.say(LineLength { line: crank, length: 15.0 });
    s.given(LineAngle { line: crank, angle_rad: 0.0 }, |n| n["t"]);
    for (p, q, length) in [(b, c, 41.5), (a, c, 50.0), (a, d, 61.9), (b, d, 39.3), (b, e, 40.1), (c, e, 55.8),
        (d, f, 36.7), (e, f, 39.4), (d, g, 49.0), (f, g, 65.7)] {
        s.distance(p, q, length);
    }
}
