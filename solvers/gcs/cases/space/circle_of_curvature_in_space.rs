use crate::space::*;

pub fn state(s: &mut Space) {
    let (p, c) = (s.point("P"), s.point("C"));
    s.off(c, [0.0, 0.0, 1.0], 21.0);
    let poles = [[0.0, 0.0, 0.0], [0.0, 41.0, 28.0], [52.0, 36.0, 14.0], [71.0, -17.0, 42.0]];
    let weights = [1.0, 3.0, 3.0, 1.0];
    let t = s.number(drawn_at(&poles, &weights, s.at("P")));
    let [at, first, second] = bezier(&poles, &weights, &t);
    s.put(p, at.clone());
    // the center is square to the wire, in the plane it is turning in, and as far as it takes to turn with it
    let center = s.coordinates(c);
    let out = way(&at, &center);
    s.comes_to(dot(&out, &first) / 100.0, 0.0);
    s.comes_to(dot(&out, &cross(&first, &second)) / 10000.0, 0.0);
    s.comes_to((dot(&out, &second) - dot(&first, &first)) / 100.0, 0.0);
}
