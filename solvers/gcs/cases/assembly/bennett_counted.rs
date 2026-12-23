use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    crate::assembly_bennett_linkage::ring(s);
    s.count();
}
