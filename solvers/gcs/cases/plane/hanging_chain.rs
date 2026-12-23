use crate::plane::*;

pub fn state(s: &mut Plane) {
    let far = s.at("P20");
    let pin: Vec<_> = (0..=20).map(|i| if i % 20 == 0 { s.fixed(&format!("P{i}")) } else { s.point(&format!("P{i}")) }).collect();
    // the pull along the chain, in links' weights: the same all the way across, and up one more with each link
    let [across, up] = [far.0 / 10.0, -10.0].map(|start| Expr::var(s.sk.add_variable(start)));
    for (k, ends) in pin.windows(2).enumerate() {
        s.distance(ends[0], ends[1], 10.0);
        let run = s.measured(DistanceX { p1: ends[1], p2: ends[0], distance: 0.0 });
        s.equation(DistanceY { p1: ends[1], p2: ends[0], distance: 0.0 }, run * (up.clone() + k as f64) / across.clone());
    }
}
