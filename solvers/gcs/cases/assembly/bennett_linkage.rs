use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let turn = ring(s);
    s.drive(turn, Coordinate::Angle, |n| n["t"]);
}

/// Four hinges in a ring. Gives the crank's on the ground.
pub fn ring(s: &mut Assembly) -> usize {
    let [crank, coupler, follower] = ["crank", "coupler", "follower"].map(|name| s.part(name));
    let leaning = [0.0, -0.5, 0.75f64.sqrt()];
    let turn = s.joint(Joint::Revolute, GROUND, frame(O, Z, X), crank, frame(O, Z, X));
    s.hinge(crank, [10.0, 0.0, 0.0], leaning, coupler, O, Z);
    s.hinge(coupler, [20.0, 0.0, 0.0], [0.0, -1.0, 0.0], follower, O, Z);
    s.hinge(follower, [10.0, 0.0, 0.0], leaning, GROUND, [-20.0, 0.0, 0.0], Y);
    turn
}
