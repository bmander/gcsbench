use crate::plane::*;

pub fn state(s: &mut Plane) {
    let (o, e, t) = (s.fixed("O"), s.point("E"), s.point("T"));
    s.distance(o, e, 30.0);
    s.distance(e, t, 20.0);
    s.drag(t);
}
