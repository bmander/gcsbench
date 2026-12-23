use crate::space::*;

pub fn state(s: &mut Space) {
    let hills = crate::space_ball_over_hills::hills(s);
    let (p, q) = (s.point("P"), s.point("Q"));
    let post = s.held_line([50.0, 50.0, 0.0], [50.0, 50.0, 100.0]);
    s.say(PointOnSurface { point: p, surface: hills });
    s.say(PointOnLine { point: q, line: post });
    s.distance(p, q, 70.0);
    s.drag(p);
}
