use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    s.fixed("A");
    s.fixed("B");
    for on in ["CAB", "FDE", "XAE", "XDB", "YAF", "YDC", "ZBF", "ZEC", "ZXY"] {
        let [p, a, b] = [0, 1, 2].map(|i| s.point(&on[i..=i]));
        s.state(Constraint::PointLineDistance(p, line(a, b), 0.0));
    }
}
