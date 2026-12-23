use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let top = s.part("top");
    for (lower, upper, foot, along) in [("lower1", "upper1", [10.0, 0.0, 0.0], Y), ("lower2", "upper2", [0.0, 10.0, 0.0], [-1.0, 0.0, 0.0])] {
        let (lower, upper) = (s.part(lower), s.part(upper));
        let end = [15.0, 0.0, 0.0];
        s.hinge(GROUND, foot, along, lower, O, Y);
        s.hinge(lower, end, Y, upper, O, Y);
        s.hinge(upper, end, Y, top, foot, along);
    }
    s.drag(top, O);
}
