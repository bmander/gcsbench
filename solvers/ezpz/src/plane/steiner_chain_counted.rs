use super::steiner_chain::ring;
use crate::sketch::Sketch;

pub fn state(s: &mut Sketch) {
    ring(s);
}
