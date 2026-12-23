use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b) = (s.fixed("A"), s.fixed("B"));
    let [c, d, e, f, x, y, z] = ["C", "D", "E", "F", "X", "Y", "Z"].map(|name| s.point(name));
    for (point, from, to) in [(c, a, b), (f, d, e), (x, a, e), (x, d, b), (y, a, f), (y, d, c), (z, b, f), (z, e, c),
        (z, x, y)] {
        let line = s.line(from, to);
        s.say(PointOnLine { point, line });
    }
    s.count();
}
