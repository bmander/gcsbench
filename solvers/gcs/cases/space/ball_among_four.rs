use crate::space::*;

pub fn state(s: &mut Space) {
    let o = s.point("O");
    let r = s.sk.add_variable(s.start["r"][0]);
    let floor = s.held_plane([0.0, 0.0, 1.0], 0.0);
    let bar = s.sk.add_cylinder(44.0, 0.0, 28.0, 0.0, 1.0, 0.0, 20.0);
    let hill = s.sk.add_cone([-15.0, 15.0, 40.0], [0.0, 0.0, -1.0], 0.75f64.atan());
    let ring = s.sk.add_torus([20.0, 55.0, 22.0], [0.0, 0.0, 1.0], 31.0, 5.0);
    for surface in [floor, bar, hill, ring] {
        s.sk.fix_entity(surface);
        let far = s.equation(PointSurfaceDistance { point: o, surface, distance: 0.0 }, Expr::var(r));
        if surface == floor {
            s.named("r", move |sk| vec![sk.measure(far).unwrap()]);
        }
    }
}
