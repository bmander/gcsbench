use crate::assembly::*;
use std::f64::consts::PI;

pub fn state(s: &mut Assembly) {
    let face: Vec<_> = (0..12).map(|i| s.part(&format!("f{i}"))).collect();
    s.say(Constraint::fixed_with_orientation(face[0], DVec3::ZERO, DQuat::IDENTITY));
    // the middle of an edge, the way along it, and the corner before it, in the face's own frame
    let middle = |k: usize| DVec3::new((0.4 * PI * k as f64).cos(), (0.4 * PI * k as f64).sin(), 0.0) * 10.0 / (0.2 * PI).tan();
    let along = |k: usize| DVec3::Z.cross(middle(k)).normalize();
    let corner = |k: usize| middle(k % 5) - 10.0 * along(k % 5);
    // a face, the edge of it that another hangs from, and that one, by its edge 0
    for (from, k, face_k) in [(0, 0, 1), (0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5), (1, 2, 6),
        (6, 3, 7), (7, 1, 8), (7, 2, 9), (7, 3, 10), (7, 4, 11)] {
        s.hinge(face[from], middle(k).to_array(), along(k).to_array(), face[face_k], middle(0).to_array(), (-along(0)).to_array());
    }
    // the edges that meet when it is closed, each by its two ends
    for (a, i, b, j) in [(1, 4, 2, 1), (1, 1, 5, 4), (1, 3, 11, 3), (2, 4, 3, 1), (2, 3, 10, 3),
        (2, 2, 11, 2), (3, 4, 4, 1), (3, 3, 9, 3), (3, 2, 10, 2), (4, 4, 5, 1),
        (4, 3, 8, 3), (4, 2, 9, 2), (5, 3, 6, 1), (5, 2, 8, 2), (6, 2, 8, 1),
        (6, 4, 11, 4), (8, 4, 9, 1), (9, 4, 10, 1), (10, 4, 11, 1)] {
        s.say(Constraint::coincident(face[a], corner(i), face[b], corner(j + 1)));
        s.say(Constraint::coincident(face[a], corner(i + 1), face[b], corner(j)));
    }
}
