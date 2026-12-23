use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let [screw, right, left, head] = ["screw", "right", "left", "head"].map(|name| s.part(name));
    s.joint(Joint::Prismatic, GROUND, frame(O, Z, X), head, frame(O, Z, X));
    for (nut, start, pitch) in [(right, 52.0, 10.0), (left, -52.0, -10.0)] {
        // it moves in the plane y = 0 and does not turn there
        let level = s.joint(Joint::Planar, GROUND, frame(O, Y, X), nut, frame(O, Y, X));
        s.say(Constraint::drive(level, Coordinate::Angle, 0.0));
        let thread = s.joint(Joint::Screw { pitch }, nut, frame(O, X, Y), screw, frame([start, 0.0, 0.0], X, Y));
        if nut == right {
            s.drive(thread, Coordinate::Angle, |n| n["t"]);
        }
        for end in [GROUND, head] {
            s.say(Constraint::distance(end, DVec3::ZERO, nut, DVec3::ZERO, 60.0));
        }
    }
}
