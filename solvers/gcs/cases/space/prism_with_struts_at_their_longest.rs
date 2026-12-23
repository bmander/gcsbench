use crate::space::*;

pub fn state(s: &mut Space) {
    let a = ["A0", "A1", "A2"].map(|name| s.fixed(name));
    let b = ["B0", "B1", "B2"].map(|name| s.point(name));
    for i in 0..3 {
        s.distance(b[i], b[(i + 1) % 3], 30.0 * 3f64.sqrt());
        s.distance(a[i], b[(i + 2) % 3], 50.0);
        s.distance(a[i], b[i], (2500.0 + 1800.0 * 3f64.sqrt()).sqrt());
    }
}
