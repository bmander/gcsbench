use crate::sketch::{Sketch, line};
use ezpz::Constraint;
use ezpz::datatypes::AngleKind;

/// As the ladder slides it turns about the point straight in from both its ends; it is shortest where the way there from
/// the corner is square to it.
pub fn state(s: &mut Sketch) {
    let (a, b) = (s.point("A"), s.point("B"));
    s.state(Constraint::Fixed(a.id_y(), 0.0));
    s.state(Constraint::Fixed(b.id_x(), 0.0));
    let corner = s.helper("K", [27.0, 64.0]);
    s.state(Constraint::Fixed(corner.id_x(), 27.0));
    s.state(Constraint::Fixed(corner.id_y(), 64.0));
    let ladder = line(a, b);
    s.state(Constraint::PointLineDistance(corner, ladder, 0.0));
    let center = s.helper("center", [50.0, 140.0]);
    s.state(Constraint::Vertical(line(a, center)));
    s.state(Constraint::Horizontal(line(b, center)));
    s.state(Constraint::LinesAtAngle(line(corner, center), ladder, AngleKind::Perpendicular));
}
