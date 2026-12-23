use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    s.fixed("K");
    let [bottom, right, top, left] =
        ["AB", "CD", "EF", "GH"].map(|side| line(s.point(&side[..1]), s.point(&side[1..])));
    s.state(Constraint::Horizontal(bottom));
    s.state(Constraint::Vertical(right));
    s.state(Constraint::Horizontal(top));
    s.state(Constraint::Vertical(left));
    s.arc(["L", "B", "C"], 5.0, bottom, right);
    s.arc(["M", "D", "E"], 5.0, right, top);
    s.arc(["N", "F", "G"], 5.0, top, left);
    s.arc(["K", "H", "A"], 5.0, left, bottom);
    let m = s.point("M");
    s.wish(Constraint::Fixed(m.id_x(), s.number("px")));
    s.wish(Constraint::Fixed(m.id_y(), s.number("py")));
}
