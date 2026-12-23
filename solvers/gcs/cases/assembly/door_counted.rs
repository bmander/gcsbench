use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let door = s.part("door");
    for height in [3.0, 17.0] {
        s.hinge(GROUND, [0.0, 0.0, height], Z, door, [0.0, 0.0, height], Z);
    }
    s.count();
}
