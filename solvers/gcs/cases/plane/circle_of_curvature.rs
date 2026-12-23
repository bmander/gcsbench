use crate::plane::*;

pub fn state(s: &mut Plane) {
    let hill = s.held_curve(Spline { weights: vec![1.0, 3.0, 3.0, 1.0], ..Spline::clamped(3, 4) },
        &[(0.0, 0.0), (18.0, 17.0), (38.0, 43.0), (84.0, -36.0)]);
    let p = s.on(hill, s.at("P"));
    s.named_point("P", p);
    let o = s.point("O");
    let circle = s.sized(o, 14.0625);
    let touch = s.on(circle, s.at("P"));
    s.say(Coincident(touch, p));
    s.say(TangentAt { a: p, b: touch });
    s.say(EqualCurvatureAt { a: p, b: touch });
}
