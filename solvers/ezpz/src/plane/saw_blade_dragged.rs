use crate::sketch::{Sketch, line};
use ezpz::Constraint;

/// A circular pattern of six: each tip is as far from the one before it as from the center.
pub fn state(s: &mut Sketch) {
    let o = s.helper("O", [0.0, 0.0]);
    s.state(Constraint::Fixed(o.id_x(), 0.0));
    s.state(Constraint::Fixed(o.id_y(), 0.0));
    let tips = [0, 1, 2, 3, 4, 5].map(|i| s.point(&format!("T{i}")));
    let notches = [0, 1, 2, 3, 4, 5].map(|i| s.point(&format!("N{i}")));
    for i in 0..5 {
        s.state(Constraint::LinesEqualLength(line(o, tips[i]), line(o, tips[i + 1])));
        s.state(Constraint::LinesEqualLength(line(o, tips[i]), line(tips[i], tips[i + 1])));
    }
    for i in 0..6 {
        s.distance(notches[i], tips[i], 18.0);
        s.distance(notches[i], tips[(i + 1) % 6], 30.0);
    }
    s.wish(Constraint::Fixed(tips[0].id_x(), s.number("px")));
    s.wish(Constraint::Fixed(tips[0].id_y(), s.number("py")));
}
