use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let ring = s.part("drive");
    let turn = s.joint(Joint::Revolute, GROUND, frame(O, Z, X), ring, frame(O, Z, X));
    s.drive(turn, Coordinate::Angle, |n| n["t"]);
    let mut last = None;
    for i in 0..6 {
        let blade = s.part(&format!("b{}", i + 1));
        // each pivot's angle is counted from a sixth of a turn on, so the pattern is one angle for all
        let (sin, cos) = (i as f64 * std::f64::consts::FRAC_PI_3).sin_cos();
        let pivot = s.joint(Joint::Revolute, GROUND, frame([50.0 * cos, 50.0 * sin, 0.0], Z, [cos, sin, 0.0]), blade, frame(O, Z, X));
        match last {
            None => s.say(Constraint::point_on_plane(ring, DVec3::ZERO, DVec3::Y, blade, DVec3::new(30.0, 0.0, 0.0))),
            Some(last) => s.say(Constraint::coupling(last, Coordinate::Angle, pivot, Coordinate::Angle, 1.0, 0.0)),
        };
        last = Some(pivot);
    }
}
