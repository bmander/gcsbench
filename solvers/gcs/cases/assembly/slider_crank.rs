use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let [crank, rod, piston] = ["crank", "rod", "piston"].map(|name| s.part(name));
    let turn = s.joint(Joint::Revolute, GROUND, frame(O, Z, X), crank, frame(O, Z, X));
    s.hinge(crank, [10.0, 0.0, 0.0], Z, rod, O, Z);
    s.hinge(rod, [30.0, 0.0, 0.0], Z, piston, O, Z);
    s.joint(Joint::Prismatic, GROUND, frame(O, X, Y), piston, frame(O, X, Y));
    s.drive(turn, Coordinate::Angle, |n| n["t"]);
}
