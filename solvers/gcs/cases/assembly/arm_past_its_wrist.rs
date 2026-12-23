use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let [turret, upper, fore, roll, pitch, tool] = ["turret", "upper", "fore", "roll", "pitch", "tool"].map(|name| s.part(name));
    s.hinge(GROUND, O, Z, turret, O, Z);
    s.hinge(turret, [0.0, 0.0, 40.0], Y, upper, O, Y);
    s.hinge(upper, [50.0, 0.0, 0.0], Y, fore, O, Y);
    s.hinge(fore, [50.0, 0.0, 0.0], X, roll, O, X);
    s.hinge(roll, O, Y, pitch, O, Y);
    s.hinge(pitch, O, X, tool, O, X);
    // the tool goes along a line, and does not turn
    let line = s.joint(Joint::Prismatic, GROUND, frame([80.0, 0.0, 44.0], Y, [0.8, 0.0, -0.6]), tool, frame(O, Y, X));
    s.drive(line, Coordinate::Z, |n| n["py"]);
}
