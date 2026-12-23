use crate::plane::*;

pub fn state(s: &mut Plane) {
    // tangent at a point of both, which says nothing of outside or inside
    let p = s.point("P");
    let coin = s.found(p, "r");
    // a radius below nothing would be the same circle again
    let radius = s.say(Radius { circle: coin, radius: 1.0 });
    s.sk.set_constraint_limits(radius, Some((0.0, f64::INFINITY)));
    for (name, radius) in [("A", 10.0), ("B", 15.0), ("C", 12.0)] {
        let center = s.at(name);
        let held = s.held_circle(center, radius);
        let (x, y) = s.at("P");
        let (a, b) = (s.on(held, (x, y)), s.on(coin, center));
        s.say(Coincident(a, b));
        s.say(TangentAt { a, b });
    }
    s.count_solutions();
}
