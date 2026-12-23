use crate::space::*;

pub fn state(s: &mut Space) {
    let a = s.fixed("A");
    let [b, c, p] = ["B", "C", "P"].map(|name| s.point(name));
    for (p1, dy, dz) in [(b, 1.0, 0.0), (b, 0.0, 1.0), (c, 0.0, 1.0)] {
        s.say(PointDistanceAlongDir { p1, p2: a, dx: 0.0, dy, dz, distance: 0.0 });
    }
    for (from, to, length) in [(a, b, 8.0), (a, c, 6.0), (b, c, 10.0), (a, p, 7.0), (b, p, 9.0), (c, p, 7.0)] {
        s.distance(from, to, length);
    }
}
