use crate::plane::*;

pub fn state(s: &mut Plane) {
    let quarter = std::f64::consts::FRAC_PI_2;
    let k = s.fixed("K");
    let [l, m, n] = ["L", "M", "N"].map(|name| s.point(name));
    let sides = [("A", "B"), ("C", "D"), ("E", "F"), ("G", "H")].map(|(from, to)| {
        let (from, to) = (s.point(from), s.point(to));
        s.line(from, to)
    });
    for (i, side) in sides.into_iter().enumerate() {
        s.say(if i % 2 == 0 { Horizontal(side) } else { Vertical(side) });
    }
    // a corner is an arc from the end of one side to the start of the next
    for (i, center) in [k, l, m, n].into_iter().enumerate() {
        let at = s.sk.point_coords(center);
        let arc = s.sk.add_arc(at.x, at.y, 5.0, (i as f64 - 2.0) * quarter, (i as f64 - 1.0) * quarter);
        s.say(Coincident(PointRef::Center(arc), center));
        s.say(Radius { circle: arc, radius: 5.0 });
        for (end, of) in [(PointRef::ArcStart(arc), PointRef::LineEnd(sides[(i + 3) % 4])),
            (PointRef::ArcEnd(arc), PointRef::LineStart(sides[i]))] {
            s.say(Coincident(end, of));
            s.say(TangentAt { a: end, b: of });
        }
    }
    s.drag(m);
}
