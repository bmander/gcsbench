use crate::sketch::{Sketch, line};
use ezpz::Constraint;

pub fn state(s: &mut Sketch) {
    let w = s.number("w");
    let first = s.fixed("A0");
    let a: Vec<_> = (0..110).map(|i| s.point(&format!("A{i}"))).collect();
    let b: Vec<_> = (0..110).map(|i| s.point(&format!("B{i}"))).collect();
    s.state(Constraint::Horizontal(line(first, a[2])));
    s.distance(first, a[2], w);
    for r in 0..10 {
        for c in 0..10 {
            let (left, top, right, bottom) = (a[11 * r + c], b[10 * r + c + 10], a[11 * r + c + 1], b[10 * r + c]);
            for (p, q) in [(left, top), (top, right), (right, bottom), (bottom, left)] {
                s.distance(p, q, 10.0);
            }
            s.distance(left, right, 200f64.sqrt());
        }
    }
}
