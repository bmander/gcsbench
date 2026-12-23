use crate::space::*;

pub fn state(s: &mut Space) {
    crate::space_mast_of_tetrahedra::mast(s, 8);
}
