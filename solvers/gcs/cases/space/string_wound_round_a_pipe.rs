use crate::space::*;

pub fn state(s: &mut Space) {
    let (p, q) = (s.point("P"), s.point("Q"));
    let a = [-24.0, -10.0, 0.0].map(Expr::from);
    let end = s.helper([10.0, 24.0, 30.0]);
    for (way, name) in [([1.0, 0.0, 0.0], "bx"), ([0.0, 1.0, 0.0], "by"), ([0.0, 0.0, 1.0], "bz")] {
        s.along(end, way, move |n| n[name]);
    }
    let b = s.coordinates(end);
    // where it meets the pipe and where it leaves it: how far round, which may be more than a turn, and how high
    let round = [("P", p), ("Q", q)].map(|(name, point)| {
        let [x, y, z] = s.at(name);
        let (angle, height) = (s.number(y.atan2(x)), s.number(z));
        s.put(point, [10.0 * angle.clone().cos(), 10.0 * angle.clone().sin(), height.clone()]);
        (angle, height)
    });
    // straight where it is off the pipe, with no corner seen from above
    let free = [(0, &a), (1, &b)].map(|(k, far): (usize, &[Expr; 3])| {
        let (angle, _) = &round[k];
        let (cos, sin) = (angle.clone().cos(), angle.clone().sin());
        s.comes_to(far[0].clone() * cos.clone() + far[1].clone() * sin.clone(), 10.0);
        (far[1].clone() * cos - far[0].clone() * sin) * if k == 0 { -1.0 } else { 1.0 }
    });
    // nor seen from the side: it climbs as fast all the way
    let [first, last] = &round;
    let climb = s.number(0.5);
    s.comes_to(first.1.clone() - climb.clone() * free[0].clone(), 0.0);
    s.comes_to(last.1.clone() - first.1.clone() - climb.clone() * 10.0 * (last.0.clone() - first.0.clone()), 0.0);
    s.comes_to(b[2].clone() - last.1.clone() - climb * free[1].clone(), 0.0);
}
