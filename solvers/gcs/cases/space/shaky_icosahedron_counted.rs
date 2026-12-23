use crate::space::*;

pub fn state(s: &mut Space) {
    let names = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"];
    let p = names.map(|name| s.point(name));
    let at = names.map(|name| glam::DVec3::from(s.at(name)));
    for i in 0..12 {
        for j in i + 1..12 {
            // the edges are the pairs that stand 40 or ten roots of six apart
            for length in [40.0, 600f64.sqrt()] {
                if (at[i].distance(at[j]) - length).abs() < 1.0e-9 && (length < 40.0 || i / 4 == j / 4) {
                    s.distance(p[i], p[j], length);
                }
            }
        }
    }
    s.count();
}
