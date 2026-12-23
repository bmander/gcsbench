use crate::space::*;

pub fn state(s: &mut Space) {
    let saddle = [
        [[0.0, 0.0, 16.0], [0.0, 40.0, 34.0], [0.0, 80.0, 12.0]],
        [[40.0, 0.0, 4.0], [40.0, 40.0, 20.0], [40.0, 80.0, 0.0]],
        [[80.0, 0.0, 20.0], [80.0, 40.0, 38.0], [80.0, 80.0, 24.0]],
    ];
    let (t, n) = (s.point("T"), s.point("N"));
    let (u, v) = (s.number(s.at("T")[0] / 80.0), s.number(s.at("T")[1] / 80.0));
    let [at, by_u, by_v] = patch(&saddle, crate::space_line_touching_a_surface::ONE_HEAVY, &u, &v);
    s.put(t, at);
    // the pole is square to the surface, and the plane is square to the pole
    let pole = s.line(t, n);
    s.say(LineLength { line: pole, length: 30.0 });
    let (from, to) = (s.coordinates(t), s.coordinates(n));
    for along in [by_u, by_v] {
        s.comes_to(dot(&way(&from, &to), &along) / 100.0, 0.0);
    }
    let plane = s.sk.add_plane(0.0, 0.0, 1.0, s.at("T")[2]);
    s.say(LinePerpendicularPlane { line: pole, plane });
    for point in [t, s.held([95.0, 20.0, 23.825]), s.held([10.0, 100.0, 15.45])] {
        s.say(PointOnPlane { point, plane });
    }
}
