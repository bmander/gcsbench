use crate::plane::*;

pub fn state(s: &mut Plane) {
    let [a, b, c] = ["A", "B", "C"].map(|name| s.fixed(name));
    let [p, q, r] = ["P", "Q", "R"].map(|name| s.point(name));
    for (from, to, length) in [(p, q, 54.0), (q, r, 46.0), (r, p, 58.0), (a, p, 52.0), (b, q, 58.0), (c, r, 48.0)] {
        s.distance(from, to, length);
    }
    s.count_solutions();
}
