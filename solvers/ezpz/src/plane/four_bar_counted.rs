use crate::sketch::Sketch;

pub fn state(s: &mut Sketch) {
    let (a, d) = (s.fixed("A"), s.fixed("D"));
    let (b, c) = (s.point("B"), s.point("C"));
    s.distance(a, b, 10.0);
    s.distance(b, c, 35.0);
    s.distance(d, c, 25.0);
}
