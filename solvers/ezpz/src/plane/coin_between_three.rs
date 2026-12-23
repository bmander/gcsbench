use crate::sketch::Sketch;
use ezpz::{CircleSide, Constraint};

pub fn state(s: &mut Sketch) {
    let coin = s.circle(s.point("P"), "r");
    for (center, radius) in [("A", 23.0), ("B", 46.0), ("C", 69.0)] {
        let center = s.fixed(center);
        let given = s.given_circle(center, radius);
        s.state(Constraint::CircleTangentToCircle(coin, given, CircleSide::Exterior));
    }
}
