use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let block = s.part("block");
    for way in [X, Y, Z] {
        let wall = Face::Plane { origin: DVec3::ZERO, normal: way.into() };
        let side = Face::Plane { origin: DVec3::ZERO, normal: -DVec3::from(way) };
        s.say(Constraint::mate(GROUND, wall, block, side, Relation::Touch { gap: 0.0 }));
    }
}
