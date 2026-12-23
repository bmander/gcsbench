use crate::sketch::{Sketch, line};
use ezpz::Constraint;
use ezpz::datatypes::{Angle, AngleKind};

/// ezpz has no ellipse. This one is said by its foci, `F` and `G`: a line touches it where the foot of the
/// square from a focus to the line is half the long axis from the center, and the point of contact is on the
/// way from one focus to the other's mirror image.
pub fn state(s: &mut Sketch) {
    let (c, a, b, p, q) = (s.point("C"), s.point("A"), s.point("B"), s.point("P"), s.point("Q"));
    let (o, east) = (s.helper("O", [0.0, 0.0]), s.helper("east", [90.0, 0.0]));
    let (f, g) = (s.helper("F", [90.0, 30.0]), s.helper("G", [10.0, 30.0]));
    for (id, at) in [(o.id_x(), 0.0), (o.id_y(), 0.0), (east.id_x(), 90.0), (east.id_y(), 0.0)] {
        s.state(Constraint::Fixed(id, at));
    }
    let phi = s.number("phi");
    let base = line(o, east);
    for (to, d, turned) in [(a, 50.0, 0.0), (b, 30.0, std::f64::consts::FRAC_PI_2), (f, 40.0, 0.0)] {
        s.distance(c, to, d);
        let angle = AngleKind::Other(Angle::from_radians(phi + turned));
        s.state(Constraint::LinesAtAngle(base, line(c, to), angle));
    }
    s.state(Constraint::Midpoint(line(f, g), c));

    // the x axis, then the y axis
    let (foot, image) = (s.helper("f", [90.0, 0.0]), s.helper("f'", [90.0, -30.0]));
    s.state(Constraint::Fixed(foot.id_y(), 0.0));
    s.state(Constraint::Vertical(line(f, foot)));
    s.state(Constraint::Midpoint(line(f, image), foot));
    s.distance(c, foot, 50.0);
    s.state(Constraint::Fixed(p.id_y(), 0.0));
    s.state(Constraint::PointLineDistance(p, line(g, image), 0.0));
    let (foot, image) = (s.helper("h", [0.0, 30.0]), s.helper("h'", [-90.0, 30.0]));
    s.state(Constraint::Fixed(foot.id_x(), 0.0));
    s.state(Constraint::Horizontal(line(f, foot)));
    s.state(Constraint::Midpoint(line(f, image), foot));
    s.distance(c, foot, 50.0);
    s.state(Constraint::Fixed(q.id_x(), 0.0));
    s.state(Constraint::PointLineDistance(q, line(g, image), 0.0));
}
