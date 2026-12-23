use crate::space::*;

pub fn state(s: &mut Space) {
    // the middle is written out, with the way it runs, as is the board's normal: a line can only be laid along a curve so
    let poles = [[0.0, -0.336, 1.152], [20.0, 15.6, 35.8], [45.0, 60.848, 5.664], [70.0, 10.8, 34.4], [100.0, 42.864, 13.752]];
    let weights = [1.0; 5];
    let [s1, t1, s2, t2] = ["S1", "T1", "S2", "T2"].map(|name| s.point(name));
    let board = s.sk.add_plane(0.0, 0.0, 1.0, 12.0);
    let through = s.held([40.0, 52.0, 36.0]);
    s.say(PointOnPlane { point: through, plane: board });
    for (center, touch, name) in [(s1, t1, "S1"), (s2, t2, "S2")] {
        let t = s.number(drawn_at(&poles, &weights, s.at(name)));
        let [at, along, _] = bezier(&poles, &weights, &t);
        s.put(center, at);
        let radius = s.line(center, touch);
        s.say(LineLength { line: radius, length: 8.0 });
        s.say(LinePerpendicularPlane { line: radius, plane: board });
        s.say(PointOnPlane { point: touch, plane: board });
        let (from, to) = (s.coordinates(center), s.coordinates(touch));
        s.comes_to(dot(&way(&from, &to), &along) / 100.0, 0.0);
    }
}
