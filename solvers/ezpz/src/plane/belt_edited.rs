use crate::sketch::{Sketch, line};

pub fn state(s: &mut Sketch) {
    let r = s.number("r");
    for center in ["O", "P", "Q"] {
        s.fixed(center);
    }
    let [first, second, third] =
        ["AB", "CD", "EF"].map(|run| line(s.point(&run[..1]), s.point(&run[1..])));
    s.arc(["P", "B", "C"], r, first, second);
    s.arc(["Q", "D", "E"], 6.0, second, third);
    s.arc(["O", "F", "A"], 10.0, third, first);
}
