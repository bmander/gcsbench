use crate::space::*;

pub fn state(s: &mut Space) {
    let hill = [
        [[0.0, 0.0, 10.0], [0.0, 40.0, 22.0], [0.0, 80.0, 6.0]],
        [[40.0, 0.0, 24.0], [40.0, 40.0, 58.0], [40.0, 80.0, 18.0]],
        [[80.0, 0.0, 4.0], [80.0, 40.0, 20.0], [80.0, 80.0, 12.0]],
    ];
    let (a, t, x) = (s.fixed("A"), s.point("T"), s.point("X"));
    let wire = s.held_line([65.0, 86.0, 62.3], [90.0, 36.0, 12.3]);
    s.say(PointOnLine { point: x, line: wire });
    let line = s.line(a, x);
    s.say(PointOnLine { point: t, line });
    let (u, v) = (s.number(s.at("T")[0] / 80.0), s.number(s.at("T")[1] / 80.0));
    let [at, by_u, by_v] = patch(&hill, ONE_HEAVY, &u, &v);
    s.put(t, at);
    let (from, to) = (s.coordinates(a), s.coordinates(x));
    s.comes_to(dot(&way(&from, &to), &cross(&by_u, &by_v)) / 1.0e5, 0.0);
}

/// The weights of a patch whose middle pole weighs 2.
pub const ONE_HEAVY: [[f64; 3]; 3] = [[1.0, 1.0, 1.0], [1.0, 2.0, 1.0], [1.0, 1.0, 1.0]];
