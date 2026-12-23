use crate::sketch::Sketch;
use ezpz::{CircleSide, Constraint};

pub fn state(s: &mut Sketch) {
    let mut held = |name, [x, y]: [f64; 2], r| {
        let center = s.helper(name, [x, y]);
        s.state(Constraint::Fixed(center.id_x(), x));
        s.state(Constraint::Fixed(center.id_y(), y));
        s.given_circle(center, r)
    };
    let (around, left, right) = (held("O", [0.0, 0.0], 60.0), held("L", [-30.0, 0.0], 30.0), held("R", [30.0, 0.0], 30.0));
    let gap: Vec<_> = (0..8).map(|i| s.circle(s.point(&format!("P{i}")), &format!("r{i}"))).collect();
    s.state(Constraint::CircleTangentToCircle(gap[0], around, CircleSide::Interior));
    // each touches the three before it
    let row = [&[left, right], &gap[..]].concat();
    for i in 2..row.len() {
        for before in i.saturating_sub(3)..i {
            s.state(Constraint::CircleTangentToCircle(row[before], row[i], CircleSide::Exterior));
        }
    }
}
