use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let bars = [1, 2, 3, 4].map(|i| (s.part(&format!("up{i}")), s.part(&format!("down{i}"))));
    let platform = s.part("platform");
    let (left, right) = ([-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    s.hinge(GROUND, O, Y, bars[0].0, left, Y);
    s.say(Constraint::point_on_plane(GROUND, DVec3::ZERO, DVec3::Z, bars[0].1, right.into()));
    for i in 0..4 {
        let (up, down) = bars[i];
        s.hinge(up, O, Y, down, O, Y);
        if i > 0 {
            s.hinge(bars[i - 1].1, left, Y, up, left, Y);
            s.hinge(bars[i - 1].0, right, Y, down, right, Y);
        }
    }
    s.hinge(bars[3].1, left, Y, platform, O, Y);
    s.say(Constraint::point_on_plane(platform, DVec3::ZERO, DVec3::Z, bars[3].0, right.into()));
    s.drag(platform, [10.0, 0.0, 1.0]);
}
