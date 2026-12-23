use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let first = ring(s);
    s.drive(first, Coordinate::Angle, |n| n["t"]);
}

/// Six links, the first held. Gives the hinge between it and the second.
pub fn ring(s: &mut Assembly) -> usize {
    let link = [1, 2, 3, 4, 5, 6].map(|i| s.part(&format!("link{i}")));
    s.say(Constraint::fixed_with_orientation(link[0], DVec3::ZERO, DQuat::IDENTITY));
    [0, 1, 2, 3, 4, 5].map(|i| {
        let far = [0.0, if i % 2 == 0 { -1.0 } else { 1.0 }, 0.0];
        s.joint(Joint::Revolute, link[i], frame([10.0, 0.0, 0.0], far, X), link[(i + 1) % 6], frame(O, Z, X))
    })[0]
}
