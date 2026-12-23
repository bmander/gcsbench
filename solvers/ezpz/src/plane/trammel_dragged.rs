use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    s.fixed("O");
    let (u, v, t) = (s.point("U"), s.point("V"), s.point("T"));
    s.state(Constraint::Fixed(u.id_y(), 0.0));
    s.state(Constraint::Fixed(v.id_x(), 0.0));
    s.distance(u, v, 20.0);
    s.state(Constraint::PointLineDistance(t, line(v, u), 0.0));
    s.distance(u, t, 15.0);
    s.wish(Constraint::Fixed(t.id_x(), s.number("px")));
    s.wish(Constraint::Fixed(t.id_y(), s.number("py")));
}
