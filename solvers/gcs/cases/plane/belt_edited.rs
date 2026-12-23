use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (o, p, q) = (s.fixed("O"), s.fixed("P"), s.fixed("Q"));
    let ((bx, by), (px, py)) = (s.at("B"), s.at("P"));
    let first = s.sized(o, 10.0);
    let second = s.circle(p, (bx - px).hypot(by - py));
    let third = s.sized(q, 6.0);
    s.given(Radius { circle: second, radius: 0.0 }, |n| n["r"]);
    for (from, on, to, onto) in [("A", first, "B", second), ("C", second, "D", third), ("E", third, "F", first)] {
        let (a, b) = (s.point(from), s.point(to));
        let run = s.line(a, b);
        s.say(PointOnCircle { point: a, circle: on });
        s.say(PointOnCircle { point: b, circle: onto });
        for circle in [on, onto] {
            s.say(CircleLineDistance { circle, line: run, left: true, distance: 0.0, far: false });
        }
    }
}
