use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let [a, b, c] = ["a", "b", "c"].map(|name| s.part(name));
    let rail = frame(O, X, Y);
    for block in [a, b, c] {
        s.joint(Joint::Prismatic, GROUND, rail, block, rail);
    }
    for (left, right) in [(a, b), (b, c)] {
        let apart = s.joint(Joint::Prismatic, left, rail, right, rail);
        s.say(Constraint::limit(apart, Coordinate::Z, 20.0, f64::INFINITY));
    }
    s.drag(b, [0.0, 0.0, 10.0]);
}
