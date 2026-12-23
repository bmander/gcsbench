use crate::plane::*;

pub fn state(s: &mut Plane) {
    s.fixed("O");
    let (u, v, t) = (s.point("U"), s.point("V"), s.point("T"));
    s.y(u, 0.0);
    s.x(v, 0.0);
    // the bar is one rigid shape: its sliders 20 apart, and the pen 15 beyond the first
    s.say(Rigid { group: [v, u, t].map(id).to_vec(), shape: vec![0.0, 0.0, 20.0, 0.0, 35.0, 0.0] });
    s.drag(t);
}
