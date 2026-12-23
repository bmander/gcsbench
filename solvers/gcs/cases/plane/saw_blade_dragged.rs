use crate::plane::*;

pub fn state(s: &mut Plane) {
    let origin = s.origin();
    let tips: Vec<_> = (0..6).map(|i| s.point(&format!("T{i}"))).collect();
    for i in 0..5 {
        let by = gcs::By::Turn { about: origin, angle_rad: std::f64::consts::FRAC_PI_3 };
        s.say(Copy { of: id(tips[i]), is: id(tips[i + 1]), by: Box::new(by) });
    }
    for i in 0..6 {
        let notch = s.point(&format!("N{i}"));
        s.distance(notch, tips[i], 18.0);
        s.distance(notch, tips[(i + 1) % 6], 30.0);
    }
    s.drag(tips[0]);
}
