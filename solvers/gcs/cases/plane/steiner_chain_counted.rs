use crate::plane::*;

pub fn state(s: &mut Plane) {
    crate::plane_steiner_chain::ring(s);
    s.count();
}
