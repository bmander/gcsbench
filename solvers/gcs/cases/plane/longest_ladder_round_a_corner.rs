use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (a, b) = (s.point("A"), s.point("B"));
    s.y(a, 0.0);
    s.x(b, 0.0);
    let corner = s.held(27.0, 64.0);
    let ladder = s.line(a, b);
    s.say(PointOnLine { point: corner, line: ladder });
    // as it slides it turns about the point straight in from both its ends, and there the corner must be square to it
    let (x, y) = (s.at("A").0, s.at("B").1);
    let center = s.helper(x, y);
    s.say(VerticalPoints(center, a));
    s.say(HorizontalPoints(center, b));
    let arm = s.line(corner, center);
    s.say(Perpendicular(arm, ladder));
}
