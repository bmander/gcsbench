use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    crate::assembly_kaleidocycle::ring(s);
    s.count();
}
