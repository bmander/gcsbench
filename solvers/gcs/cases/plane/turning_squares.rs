use crate::plane::*;

pub fn state(s: &mut Plane) {
    let a: Vec<_> = (0..110).map(|i| if i == 0 { s.fixed("A0") } else { s.point(&format!("A{i}")) }).collect();
    let b: Vec<_> = (0..110).map(|i| s.point(&format!("B{i}"))).collect();
    for row in 0..10 {
        for column in 0..10 {
            let (left, right) = (a[11 * row + column], a[11 * row + column + 1]);
            let (bottom, top) = (b[10 * row + column], b[10 * row + column + 10]);
            // a square is one rigid shape, clockwise from the left
            s.say(Rigid { group: [left, top, right, bottom].map(id).to_vec(),
                shape: vec![0.0, 0.0, 0.0, 10.0, 10.0, 10.0, 10.0, 0.0] });
        }
    }
    s.say(HorizontalPoints(a[0], a[2]));
    s.given(PointDistance { p1: a[0], p2: a[2], distance: 0.0 }, |n| n["w"]);
}
