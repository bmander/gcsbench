use crate::sketch::{Sketch, line};
use ezpz::Constraint;
use ezpz::datatypes::AngleKind;

/// Each link hangs along the pull in it. The pulls are drawn beside the chain, from one point to places a link's weight
/// apart up a line: the pull has the same way across at every link, and one weight more up with each.
pub fn state(s: &mut Sketch) {
    let pole = s.helper("pole", [-10.0, -80.0]);
    let mut last = s.fixed("P0");
    for k in 0..20 {
        let name = format!("P{}", k + 1);
        let next = if k == 19 { s.fixed(&name) } else { s.point(&name) };
        s.distance(last, next, 10.0);
        let up = -100.0 + 10.0 * k as f64;
        let end = s.helper(&format!("up{k}"), [0.0, up]);
        s.state(Constraint::Fixed(end.id_x(), 0.0));
        s.state(Constraint::Fixed(end.id_y(), up));
        s.state(Constraint::LinesAtAngle(line(last, next), line(pole, end), AngleKind::Parallel));
        last = next;
    }
}
