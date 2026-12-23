use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let facet: Vec<_> = (0..36).map(|k| s.part(&format!("f{k}"))).collect();
    let half = 0.75f64.sqrt();
    for k in 0..36 {
        let lean = if k % 2 == 0 { 0.5 } else { -0.5 };
        if k % 6 < 5 {
            // the edge that goes back from the right corner of the one is that from the left corner of the next
            s.hinge(facet[k], [20.0, 0.0, 0.0], [lean, half, 0.0], facet[k + 1], O, [-lean, half, 0.0]);
        }
        if k < 30 {
            s.hinge(facet[k], [20.0 * lean, 20.0 * half, 0.0], X, facet[k + 6], O, X);
        }
    }
    s.say(Constraint::coincident(GROUND, DVec3::ZERO, facet[0], DVec3::ZERO));
    let corner = DVec3::new(20.0, 0.0, 0.0);
    for normal in [DVec3::Y, DVec3::Z] {
        s.say(Constraint::point_on_plane(GROUND, DVec3::ZERO, normal, facet[5], corner));
    }
    s.given(Constraint::distance(GROUND, DVec3::ZERO, facet[5], corner, 0.0), |n| n["w"]);
    s.say(Constraint::point_on_plane(GROUND, DVec3::ZERO, DVec3::Z, facet[24], DVec3::ZERO));
}
