use crate::sketch::{Sketch, line};
use ezpz::Constraint;
use ezpz::datatypes::AngleKind;

const OUTSIDE: [[f64; 2]; 7] = [[0.0, 0.0], [90.0, 0.0], [114.0, 32.0], [70.0, 32.0], [46.0, 64.0], [24.0, 64.0], [0.0, 40.0]];

/// ezpz has no distance between lines that is not a number: the thickness is drawn, a line square to each
/// side from its inner run, and all of them are made equal.
pub fn state(s: &mut Sketch) {
    let p: Vec<_> = (0..7).map(|i| {
        let p = s.helper(&format!("P{i}"), OUTSIDE[i]);
        s.state(Constraint::Fixed(p.id_x(), OUTSIDE[i][0]));
        s.state(Constraint::Fixed(p.id_y(), OUTSIDE[i][1]));
        p
    }).collect();
    let q: Vec<_> = (0..7).map(|i| s.point(&format!("Q{i}"))).collect();
    let mut first = None;
    // each side of the outline, and how far along it and across it its foot starts
    for (a, b, foot) in [(0, 1, [4.0, 0.0]), (1, 2, [91.2, 1.6]), (2, 3, [101.0, 32.0]), (3, 4, [68.4, 34.1]), (4, 5, [42.0, 64.0]), (6, 0, [0.0, 40.0])] {
        s.state(Constraint::LinesAtAngle(line(p[a], p[b]), line(q[a], q[b]), AngleKind::Parallel));
        let foot = s.helper(&format!("foot{a}"), foot);
        s.state(Constraint::PointLineDistance(foot, line(p[a], p[b]), 0.0));
        let across = line(foot, q[a]);
        s.state(Constraint::LinesAtAngle(across, line(p[a], p[b]), AngleKind::Perpendicular));
        match first {
            None => first = Some(across),
            Some(first) => s.state(Constraint::LinesEqualLength(first, across)),
        }
    }
    // the inner arc, square to the sides it runs into
    let o = s.helper("O", [24.0, 40.0]);
    s.state(Constraint::Fixed(o.id_x(), 24.0));
    s.state(Constraint::Fixed(o.id_y(), 40.0));
    s.state(Constraint::Vertical(line(o, q[5])));
    s.state(Constraint::Horizontal(line(o, q[6])));
    s.distance(q[0], q[1], s.number("inside"));
}
