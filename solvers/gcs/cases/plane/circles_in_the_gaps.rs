use crate::plane::*;

pub fn state(s: &mut Plane) {
    let around = s.held_circle((0.0, 0.0), 60.0);
    let mut last = vec![s.held_circle((-30.0, 0.0), 30.0), s.held_circle((30.0, 0.0), 30.0)];
    for i in 0..8 {
        let center = s.point(&format!("P{i}"));
        let circle = s.found(center, &format!("r{i}"));
        if i == 0 {
            s.say(CircleCircleTangent { c1: around, c2: circle, external: false });
        }
        for &other in last.iter().rev().take(3) {
            s.touch(other, circle);
        }
        last.push(circle);
    }
}
