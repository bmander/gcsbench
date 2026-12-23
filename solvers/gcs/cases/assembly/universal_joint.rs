use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let [input, spider, output] = ["input", "spider", "output"].map(|name| s.part(name));
    let (sin, cos) = 35f64.to_radians().sin_cos();
    let turn = s.joint(Joint::Revolute, GROUND, frame(O, X, Y), input, frame(O, X, Y));
    s.hinge(GROUND, O, [cos, sin, 0.0], output, O, X);
    s.hinge(input, O, Y, spider, O, X);
    s.hinge(output, O, Y, spider, O, Y);
    s.drive(turn, Coordinate::Angle, |n| n["t"]);
}
