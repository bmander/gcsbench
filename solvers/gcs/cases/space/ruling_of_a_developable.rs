use crate::space::*;

pub fn state(s: &mut Space) {
    let low = [[30.0, 0.0, 0.0], [50.0, 20.0, 0.0], [70.0, 60.0, 20.0], [90.0, 120.0, 100.0]];
    let high = [[72.0, 0.0, 0.0], [92.0, 48.0, 0.0], [112.0, 116.0, 48.0], [132.0, 204.0, 184.0]];
    let (p, q) = (s.point("P"), s.point("Q"));
    let ends = [(p, "P", low, [1.0; 4]), (q, "Q", high, [1.0, 2.0, 4.0, 8.0])].map(|(end, name, poles, weights)| {
        let t = s.number(drawn_at(&poles, &weights, s.at(name)));
        let [at, along, _] = bezier(&poles, &weights, &t);
        s.put(end, at.clone());
        (at, along)
    });
    s.along(p, [1.0, 0.0, 0.0], |n| n["d"]);
    // the ruling is in one plane with the two edges
    let square = cross(&ends[0].1, &ends[1].1);
    s.comes_to(dot(&way(&ends[0].0, &ends[1].0), &square) / 1.0e5, 0.0);
}
