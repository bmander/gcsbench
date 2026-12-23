use crate::space::*;

pub fn state(s: &mut Space) {
    let [h, k, a, b, c, d, e, f] = ["H", "K", "A", "B", "C", "D", "E", "F"].map(|name| s.point(name));
    for (p, q, length) in [(a, b, 8.0), (b, c, 52f64.sqrt()), (c, a, 52f64.sqrt()), (d, e, 6.0), (e, f, 34f64.sqrt()),
        (f, d, 34f64.sqrt())] {
        s.distance(p, q, length);
    }
    for end in [h, k] {
        for (p, length) in [(a, 13.0), (b, 13.0), (c, 15.0), (d, 13.0), (e, 13.0), (f, 15.0)] {
            s.distance(end, p, length);
        }
    }
    s.count();
}
