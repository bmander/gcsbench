use crate::plane::*;

pub fn state(s: &mut Plane) {
    // each long axis ends where the two marks meet: the first's farthest from O1, the second's nearest to O2
    let (o1, o2, f1, f2) = (s.fixed("O1"), s.fixed("O2"), s.point("F1"), s.point("F2"));
    let gear = |s: &mut Plane, away: PointRef, near: PointRef| {
        let (a, b) = (s.sk.point_coords(away), s.sk.point_coords(near));
        let middle = (a + b) / 2.0;
        let ellipse = s.sk.add_ellipse(middle, middle + (b - a).normalize() * 50.0, 40.0);
        s.say(MajorRadius { ellipse, radius: 50.0 });
        s.say(MinorRadius { ellipse, radius: 40.0 });
        s.say(Coincident(PointRef::Focus(ellipse), near));
        s.say(SymmetricPoint { p1: away, p2: near, about: PointRef::Center(ellipse) });
        ellipse
    };
    let (first, second) = (gear(s, o1, f1), gear(s, f2, o2));
    let t = s.at("T");
    let (a, b) = (s.on(first, t), s.on(second, t));
    s.named_point("T", a);
    s.say(Coincident(a, b));
    s.say(TangentAt { a, b });
    // a length starts again where it comes round to nothing, so both are taken from the other end of the axis
    let behind = |s: &mut Plane, gear: EntityId| {
        let (center, end) = (s.sk.point_coords(PointRef::Center(gear)), s.sk.point_coords(PointRef::MajorEnd(gear)));
        let place = s.sk.add_contact(gear, 2.0 * center - end);
        s.sk.fix_entity(place);
        PointRef::OnCurve(place)
    };
    let (from, to) = (behind(s, first), behind(s, second));
    let rolled = s.measured(CurveLength { from, to: a, length: 0.0 });
    s.equation(CurveLength { from: b, to, length: 0.0 }, rolled);
    s.put(f1, |n| 60.0 * n["t"].cos(), |n| 60.0 * n["t"].sin());
}
