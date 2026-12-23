use crate::space::*;

pub fn state(s: &mut Space) {
    let platform = s.part("platform");
    // four marks at fixed distances may turn into their mirror image, and a rigid part may not
    let [x, y, z] = [X, Y, Z].map(|way| platform.along(&way.map(Expr::from)));
    s.comes_to(dot(&cross(&x, &y), &z), 1.0);
    for (foot, joint, length) in [
        ([50.0, 1.0, -2.0], [18.0, 13.0, -5.0], 68.0),
        ([47.0, 16.0, -1.0], [23.0, 19.0, -5.0], 67.0),
        ([-41.0, 26.0, -2.0], [23.0, 19.0, 0.0], 58.0),
        ([-50.0, -1.0, -3.0], [-23.0, 11.0, 6.0], 54.0),
        ([11.0, -53.0, 2.0], [-11.0, -35.0, 5.0], 54.0),
        ([52.0, -4.0, -1.0], [29.0, -12.0, -8.0], 61.0),
    ] {
        let leg = way(&foot.map(Expr::from), &platform.place(&joint.map(Expr::from)));
        s.comes_to(dot(&leg, &leg) / length, length);
    }
    s.count_solutions();
}

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];
