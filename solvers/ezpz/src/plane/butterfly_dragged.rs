use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let o = s.helper("O", [0.0, 0.0]);
    s.state(Constraint::Fixed(o.id_x(), 0.0));
    s.state(Constraint::Fixed(o.id_y(), 0.0));
    let [m, a, b, c, d] = ["M", "A", "B", "C", "D"].map(|p| s.point(p));
    s.distance(o, m, 40.0);
    s.distance(m, a, 30.0);
    s.distance(o, c, 32.0);
    s.distance(a, c, 28.0);
    s.state(Constraint::Symmetric(line(o, m), a, b));
    s.state(Constraint::Symmetric(line(o, m), c, d));
    s.wish(Constraint::Fixed(a.id_x(), s.number("px")));
    s.wish(Constraint::Fixed(a.id_y(), s.number("py")));
}
