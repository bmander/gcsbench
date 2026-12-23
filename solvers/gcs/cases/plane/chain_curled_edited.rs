use crate::plane::*;

pub fn state(s: &mut Plane) {
    let p: Vec<_> = (0..13).map(|i| if i == 0 { s.fixed("P0") } else { s.point(&format!("P{i}")) }).collect();
    let links: Vec<_> = (0..12).map(|i| s.line(p[i], p[i + 1])).collect();
    s.say(Horizontal(links[0]));
    for i in 0..12 {
        s.say(LineLength { line: links[i], length: 10.0 });
        if i > 0 {
            s.given(Angle { l1: links[i - 1], l2: links[i], angle_rad: 0.0 }, |n| n["a"]);
        }
    }
}
