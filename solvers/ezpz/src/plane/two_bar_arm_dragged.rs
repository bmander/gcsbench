use crate::sketch::Sketch;
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let (o, e, t) = (s.fixed("O"), s.point("E"), s.point("T"));
    s.distance(o, e, 30.0);
    s.distance(e, t, 20.0);
    s.wish(Constraint::Fixed(t.id_x(), s.number("px")));
    s.wish(Constraint::Fixed(t.id_y(), s.number("py")));
}
