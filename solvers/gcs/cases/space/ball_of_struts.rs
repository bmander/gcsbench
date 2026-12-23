use crate::space::*;

pub fn state(s: &mut Space) {
    const OVER: [(usize, usize); 30] = [(0, 2), (0, 4), (0, 6), (0, 8), (0, 9), (1, 3), (1, 4), (1, 6), (1, 10), (1, 11),
        (2, 5), (2, 7), (2, 8), (2, 9), (3, 5), (3, 7), (3, 10), (3, 11), (4, 6), (4, 8), (4, 10), (5, 7), (5, 8),
        (5, 10), (6, 9), (6, 11), (7, 9), (7, 11), (8, 10), (9, 11)];
    let p: Vec<_> = (0..42).map(|i| {
        let name = format!("P{i}");
        if [12, 15, 24].contains(&i) { s.fixed(&name) } else { s.point(&name) }
    }).collect();
    let golden = (1.0 + 5f64.sqrt()) / 2.0;
    let short = 50.0 * (2.0 - (2.0 + 2.0 / 5f64.sqrt()).sqrt()).sqrt();
    for (i, (a, b)) in OVER.into_iter().enumerate() {
        s.distance(p[a], p[12 + i], short);
        s.distance(p[b], p[12 + i], short);
        for (j, (c, d)) in OVER.into_iter().enumerate().skip(i + 1) {
            // two edges of one face: they share a corner, and there is an edge between the other two
            let others = if a == c { (b, d) } else if a == d { (b, c) } else if b == c { (a, d) } else if b == d { (a, c) }
                else { continue };
            if OVER.contains(&others) || OVER.contains(&(others.1, others.0)) {
                s.distance(p[12 + i], p[12 + j], 50.0 / golden);
            }
        }
    }
}
