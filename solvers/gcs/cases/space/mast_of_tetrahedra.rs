use crate::space::*;

pub fn state(s: &mut Space) {
    mast(s, 20);
}

/// Tetrahedra face to face, the first at a corner of the axes.
pub fn mast(s: &mut Space, count: usize) {
    let p: Vec<_> = (0..count + 3).map(|i| if i == 0 { s.fixed("P0") } else { s.point(&format!("P{i}")) }).collect();
    for (p1, dy, dz) in [(p[1], 1.0, 0.0), (p[1], 0.0, 1.0), (p[2], 0.0, 1.0)] {
        s.say(PointDistanceAlongDir { p1, p2: p[0], dx: 0.0, dy, dz, distance: 0.0 });
    }
    for i in 0..count + 2 {
        s.distance(p[i], p[i + 1], 10.0);
        if i <= count {
            s.distance(p[i], p[i + 2], 10.0);
        }
        if i < count {
            s.given(PointDistance { p1: p[i], p2: p[i + 3], distance: 0.0 }, |n| n["w"]);
        }
    }
}
