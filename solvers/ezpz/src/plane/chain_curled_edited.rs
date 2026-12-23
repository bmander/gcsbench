use crate::sketch::{Sketch, line};
use ezpz::Constraint;
use ezpz::datatypes::{Angle, AngleKind};

pub fn state(s: &mut Sketch) {
    let a = AngleKind::Other(Angle::from_radians(s.number("a")));
    let first = s.fixed("P0");
    s.state(Constraint::Horizontal(line(first, s.point("P1"))));
    let joints: Vec<_> = (0..13).map(|i| s.point(&format!("P{i}"))).collect();
    for link in joints.windows(2) {
        s.distance(link[0], link[1], 10.0);
    }
    for two in joints.windows(3) {
        s.state(Constraint::LinesAtAngle(line(two[0], two[1]), line(two[1], two[2]), a));
    }
}
