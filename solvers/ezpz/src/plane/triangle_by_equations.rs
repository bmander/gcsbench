use crate::sketch::{Sketch, line};
use ezpz::Constraint;

/// ezpz has no equations, and no length that is not a number but a circle's radius. The equations are laid
/// out as lengths along lines, end to end, each made equal to the side it stands for.
pub fn state(s: &mut Sketch) {
    let (a, b, c) = (s.fixed("A"), s.point("B"), s.point("C"));
    s.state(Constraint::Horizontal(line(a, b)));
    // the perimeter: AB, then BC, then CA, on the x axis
    let (after_bc, after_ca) = (s.helper("after BC", [46.8, 0.0]), s.helper("after CA", [84.0, 0.0]));
    s.state(Constraint::Horizontal(line(a, after_bc)));
    s.state(Constraint::Fixed(after_ca.id_x(), 84.0));
    s.state(Constraint::Fixed(after_ca.id_y(), 0.0));
    s.state(Constraint::LinesEqualLength(line(b, after_bc), line(b, c)));
    s.state(Constraint::LinesEqualLength(line(after_bc, after_ca), line(c, a)));
    // BC and 22 more is twice CA, on the y axis
    let (once, twice, less) = (s.helper("once", [0.0, 23.9]), s.helper("twice", [0.0, 47.7]), s.helper("less", [0.0, 25.7]));
    s.state(Constraint::Vertical(line(a, once)));
    s.state(Constraint::Vertical(line(a, twice)));
    s.state(Constraint::LinesEqualLength(line(a, once), line(c, a)));
    s.state(Constraint::Midpoint(line(a, twice), once));
    s.state(Constraint::Vertical(line(a, less)));
    s.state(Constraint::LinesEqualLength(line(a, less), line(b, c)));
    s.state(Constraint::VerticalDistance(twice, less, 22.0));
    // the height is AB less 4
    let (foot, short) = (s.helper("foot", [13.0, 0.0]), s.helper("short", [20.0, 0.0]));
    s.state(Constraint::Vertical(line(foot, c)));
    s.state(Constraint::Horizontal(line(a, foot)));
    s.state(Constraint::Horizontal(line(a, short)));
    s.state(Constraint::HorizontalDistance(b, short, 4.0));
    s.state(Constraint::LinesEqualLength(line(a, short), line(foot, c)));
}
