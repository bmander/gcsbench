use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b, c) = (s.fixed("A"), s.point("B"), s.point("C"));
    s.y(b, 0.0);
    let base = s.line(a, b);
    let ab = s.measured(LineLength { line: base, length: 0.0 });
    let ca = s.measured(PointDistance { p1: c, p2: a, distance: 0.0 });
    let bc = s.measured(PointDistance { p1: b, p2: c, distance: 0.0 });
    s.equation(PointDistance { p1: b, p2: c, distance: 0.0 }, 2.0 * ca.clone() - 22.0);
    s.equation(PointLineDistance { point: c, line: base, distance: 0.0 }, ab - 4.0);
    s.equation(LineLength { line: base, length: 0.0 }, 84.0 - bc - ca);
}
