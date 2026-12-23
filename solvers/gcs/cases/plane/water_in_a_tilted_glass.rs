use crate::plane::*;

pub fn state(s: &mut Plane) {
    let o = s.origin();
    let [a, c, d, l, r] = ["A", "C", "D", "L", "R"].map(|name| s.point(name));
    // the glass
    s.distance(o, a, 40.0);
    s.distance(o, c, 110.0);
    let [bottom, near, far] = [(o, a), (o, c), (a, d)].map(|(p, q)| s.line(p, q));
    s.say(Perpendicular(bottom, near));
    s.say(Perpendicular(bottom, far));
    s.distance(a, d, 110.0);
    s.put(a, |n| -40.0 * n["t"].cos(), |n| 40.0 * n["t"].sin());
    // its surface is level, from the near wall to the bottom or the far wall: it is above the one and within the other, and on one of them
    s.say(PointOnLine { point: r, line: near });
    s.say(HorizontalPoints(l, r));
    let [above, within] = [(bottom, a), (far, o)].map(|(line, inside)| {
        let inner = if line == bottom { c } else { inside };
        let side = s.sk.measure_constraint(&PointLineDistance { point: inner, line, distance: 0.0 }).unwrap().signum();
        let range = if side > 0.0 { (0.0, f64::INFINITY) } else { (f64::NEG_INFINITY, 0.0) };
        let off = s.say(PointLineDistance { point: l, line, distance: 0.0 });
        s.sk.set_constraint_limits(off, Some(range));
        s.measured(PointLineDistance { point: l, line, distance: 0.0 })
    });
    let nothing = s.sk.add_variable(0.0);
    s.say(VariableValue { variable: nothing, value: 0.0 });
    s.equation(VariableValue { variable: nothing, value: 0.0 }, above * within / 40.0);
    // the water's area, by its corners: the bottom's far end counts for nothing once L is on the bottom
    let [[lx, ly], [rx, ry], [ax, ay]] = [l, r, a].map(|p| {
        [s.measured(DistanceX { p1: p, p2: o, distance: 0.0 }), s.measured(DistanceY { p1: p, p2: o, distance: 0.0 })]
    });
    let depth = s.sk.add_variable(30.0);
    s.say(VariableValue { variable: depth, value: 30.0 });
    s.equation(VariableValue { variable: depth, value: 0.0 },
        (rx * ly.clone() - ry * lx.clone() + lx * ay - ly * ax) / 80.0);
}
