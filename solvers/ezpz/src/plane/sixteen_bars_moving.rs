use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let w = s.number("w");
    let held = s.fixed("A0");
    let [a, b] = ["A", "B"].map(|row| [0, 1, 2, 3].map(|i| s.point(&format!("{row}{i}"))));
    s.state(Constraint::Horizontal(line(held, a[1])));
    s.distance(held, a[1], w);
    let squares = [[881, 3281, 6161, 3761], [3281, 881, 3761, 6161], [6161, 3761, 881, 3281], [3761, 6161, 3281, 881]];
    for (i, row) in squares.iter().enumerate() {
        for (j, square) in row.iter().enumerate() {
            s.distance(a[i], b[j], f64::from(*square).sqrt());
        }
    }
}
