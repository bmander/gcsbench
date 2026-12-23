use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let (fork, tube) = (s.part("fork"), s.part("tube"));
    s.hinge(GROUND, O, Z, fork, O, Z);
    s.hinge(fork, [0.0, 0.0, 10.0], Y, tube, O, Y);
    // a point 10 along the tube is that far toward the star; how high it is follows
    for (way, u) in [(DVec3::X, "ux"), (DVec3::Y, "uy")] {
        let plane = Face::Plane { origin: DVec3::ZERO, normal: way };
        let point = Face::Sphere { center: DVec3::new(10.0, 0.0, 0.0), radius: 0.0 };
        s.given(Constraint::mate(GROUND, plane, tube, point, Relation::Touch { gap: 0.0 }), move |n| 10.0 * n[u]);
    }
}
