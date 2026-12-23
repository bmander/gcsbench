use crate::plane::*;

pub fn state(s: &mut Plane) {
    let a = [0, 1, 2, 3].map(|i| if i == 0 { s.fixed("A0") } else { s.point(&format!("A{i}")) });
    let b = [0, 1, 2, 3].map(|i| s.point(&format!("B{i}")));
    s.y(a[1], 0.0);
    for i in 0..4 {
        for j in 0..4 {
            s.distance(a[i], b[j], [[881, 3281, 6161, 3761], [3281, 881, 3761, 6161], [6161, 3761, 881, 3281],
                [3761, 6161, 3281, 881]].map(|row| row.map(|square| f64::from(square).sqrt()))[i][j]);
        }
    }
    s.given(DistanceX { p1: a[1], p2: a[0], distance: 0.0 }, |n| n["w"]);
}
