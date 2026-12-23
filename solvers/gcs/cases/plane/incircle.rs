use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b, c, i) = (s.fixed("A"), s.fixed("B"), s.fixed("C"), s.point("I"));
    let circle = s.found(i, "r");
    for (from, to) in [(a, b), (b, c), (c, a)] {
        let line = s.line(from, to);
        s.say(CircleLineDistance { circle, line, left: true, distance: 0.0, far: false });
    }
}
