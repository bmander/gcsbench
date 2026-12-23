use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let platform = s.part("platform");
    for i in 0..3 {
        let (sin, cos) = (i as f64 * std::f64::consts::TAU / 3.0).sin_cos();
        let arm = s.part(&format!("arm{}", i + 1));
        let motor = s.joint(Joint::Revolute, GROUND, frame([10.0 * cos, 10.0 * sin, 0.0], [-sin, cos, 0.0], [cos, sin, 0.0]),
            arm, frame(O, Y, X));
        let angle = ["t1", "t2", "t3"][i];
        s.drive(motor, Coordinate::Angle, move |n| n[angle]);
        for side in [2.0, -2.0] {
            let ball = DVec3::new(4.0 * cos - side * sin, 4.0 * sin + side * cos, 0.0);
            s.say(Constraint::distance(arm, DVec3::new(8.0, side, 0.0), platform, ball, 20.0));
        }
    }
}
