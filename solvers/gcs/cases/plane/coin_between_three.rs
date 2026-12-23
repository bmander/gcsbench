use crate::plane::*;

pub fn state(s: &mut Plane) {
    let [a, b, c] = [("A", 23.0), ("B", 46.0), ("C", 69.0)].map(|(name, radius)| {
        let center = s.fixed(name);
        s.sized(center, radius)
    });
    let p = s.point("P");
    let coin = s.found(p, "r");
    for held in [a, b, c] {
        s.touch(held, coin);
    }
}
