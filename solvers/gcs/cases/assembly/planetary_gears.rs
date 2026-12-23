use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let (sun, carrier) = (s.part("sun"), s.part("carrier"));
    let centered = frame(O, Z, X);
    let turn = s.joint(Joint::Revolute, GROUND, centered, sun, centered);
    s.drive(turn, Coordinate::Angle, |n| n["t"]);
    // seen from the carrier, every gear turns about a pin that stands
    let of_sun = s.joint(Joint::Revolute, carrier, centered, sun, centered);
    let of_ring = s.joint(Joint::Revolute, carrier, centered, GROUND, centered);
    for i in 0..3 {
        let planet = s.part(&format!("p{}", i + 1));
        let (sin, cos) = (i as f64 * std::f64::consts::TAU / 3.0).sin_cos();
        let own = s.joint(Joint::Revolute, carrier, frame([36.0 * cos, 36.0 * sin, 0.0], Z, X), planet, centered);
        s.say(Constraint::gear(of_sun, own, [20, 16]));
        s.say(Constraint::new(ConstraintKind::Gear { joint1: of_ring, joint2: own, teeth: [52, 16], internal: true, phase: 0.0 }));
    }
}
