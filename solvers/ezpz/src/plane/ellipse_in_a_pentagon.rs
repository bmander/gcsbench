use crate::sketch::{Sketch, line};
use ezpz::Constraint;
use ezpz::datatypes::{AngleKind, inputs::DatumDistance};

const CORNERS: [[f64; 2]; 5] = [[4.0, -37.0], [52.0, -1.0], [70.0, 50.0], [-20.0, 45.0], [-50.0, -40.0]];

/// ezpz has no ellipse. This one is said by a focus, `F`: a line touches it where the foot of the square from a
/// focus to the line is as far from the center as the end of the long axis is.
pub fn state(s: &mut Sketch) {
    let (c, a, b) = (s.point("C"), s.point("A"), s.point("B"));
    // begun where the start's axes put it
    let focus = s.helper("F", [42.5, 8.3]);
    // a number to be found is a coordinate of a point
    let size = s.helper("half the long axis", [46.1, 0.0]);
    s.state(Constraint::Fixed(size.id_y(), 0.0));
    let half = DatumDistance::new(size.id_x());
    s.state(Constraint::DistanceVar(c, a, half));
    s.state(Constraint::PointLineDistance(focus, line(c, a), 0.0));
    s.state(Constraint::DistanceVar(focus, b, half));
    s.state(Constraint::LinesAtAngle(line(c, a), line(c, b), AngleKind::Perpendicular));

    let corners = [0, 1, 2, 3, 4].map(|i| {
        let corner = s.helper(&format!("corner {i}"), CORNERS[i]);
        s.state(Constraint::Fixed(corner.id_x(), CORNERS[i][0]));
        s.state(Constraint::Fixed(corner.id_y(), CORNERS[i][1]));
        corner
    });
    for i in 0..5 {
        let (p, q) = (CORNERS[i], CORNERS[(i + 1) % 5]);
        let side = line(corners[i], corners[(i + 1) % 5]);
        let foot = s.helper(&format!("foot {i}"), [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]);
        s.state(Constraint::PointLineDistance(foot, side, 0.0));
        s.state(Constraint::LinesAtAngle(side, line(focus, foot), AngleKind::Perpendicular));
        s.state(Constraint::DistanceVar(c, foot, half));
    }
}
