use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let (jib, trolley) = (s.part("jib"), s.part("trolley"));
    s.hinge(GROUND, [0.0, 0.0, 60.0], Z, jib, O, Z);
    let along = s.joint(Joint::Prismatic, jib, frame(O, X, Y), trolley, frame(O, X, Y));
    s.say(Constraint::limit(along, Coordinate::Z, 15.0, 50.0));
    s.drag(trolley, O);
}
