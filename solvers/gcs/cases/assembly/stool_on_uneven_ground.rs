use crate::space::*;

pub fn state(s: &mut Space) {
    let stool = s.part("stool");
    s.off(stool.marks[0], [1.0, 0.0, 0.0], 48.0);
    s.off(stool.marks[0], [0.0, 1.0, 0.0], 56.0);
    s.off(stool.marks[1], [0.0, 1.0, 0.0], 56.0);
    let ground = s.held_surface(&[
        vec![[0.0, 0.0, 8.0], [0.0, 48.0, 24.0], [0.0, 96.0, 0.0]],
        vec![[48.0, 0.0, 0.0], [48.0, 48.0, -16.0], [48.0, 96.0, 32.0]],
        vec![[96.0, 0.0, 16.0], [96.0, 48.0, 40.0], [96.0, 96.0, 8.0]],
    ], SurfaceBasis { u: Spline::clamped(2, 3), v: Spline::clamped(2, 3), weights: vec![] });
    for (name, foot) in [("P", [14.7, -44.832, -39.424]), ("Q", [-9.355, 0.3408, -55.9744]), ("R", [35.185, 5.5824, -38.0032])] {
        let point = s.point(name);
        s.put(point, stool.place(&foot.map(Expr::from)));
        s.say(PointOnSurface { point, surface: ground });
    }
}
