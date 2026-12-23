use crate::sketch::{Sketch, line};
use ezpz::Constraint;

/// ezpz has no ellipse, and no rolling. Where the two ellipses touch, each is the other's mirror image, so
/// the way from focus to focus is straight, and the second's is as far from there as the first's shaft.
/// The two radii of the first to that point add up to 100, as the ways from it to the two shafts do.
pub fn state(s: &mut Sketch) {
    let t = s.number("t");
    let [o1, o2] = [("O1", 0.0), ("O2", 100.0)].map(|(name, x)| {
        let p = s.helper(name, [x, 0.0]);
        s.state(Constraint::Fixed(p.id_x(), x));
        s.state(Constraint::Fixed(p.id_y(), 0.0));
        p
    });
    let [f1, f2, touch] = ["F1", "F2", "T"].map(|p| s.point(p));
    // no signed angle about a shaft: the focus is put in place
    s.state(Constraint::Fixed(f1.id_x(), 60.0 * t.cos()));
    s.state(Constraint::Fixed(f1.id_y(), 60.0 * t.sin()));
    s.state(Constraint::Fixed(touch.id_y(), 0.0));
    s.state(Constraint::LinesEqualLength(line(touch, f1), line(touch, o2)));
    s.state(Constraint::LinesEqualLength(line(touch, f2), line(touch, o1)));
    s.state(Constraint::PointLineDistance(f2, line(f1, touch), 0.0));
}
