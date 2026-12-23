use crate::plane::*;

pub fn state(s: &mut Plane) {
    let weighted = || Spline { weights: vec![1.0, 3.0, 3.0, 1.0], ..Spline::clamped(3, 4) };
    let low = s.held_curve(weighted(), &[(0.0, 0.0), (26.0, 35.0), (55.0, 47.0), (81.0, 13.0)]);
    let high = s.held_curve(weighted(), &[(-4.2, 25.35), (23.8, 72.35), (56.8, 61.35), (88.8, 2.35)]);
    let o = s.point("O");
    let coin = s.sized(o, 12.5);
    for (name, curve) in [("P", low), ("Q", high)] {
        let (p, touch) = (s.on(curve, s.at(name)), s.on(coin, s.at(name)));
        s.named_point(name, p);
        s.say(Coincident(p, touch));
        s.say(TangentAt { a: p, b: touch });
    }
}
