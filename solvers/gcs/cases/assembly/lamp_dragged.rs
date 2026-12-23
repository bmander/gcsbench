use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let [arm, stay, elbow, boom, link, head] = ["arm", "stay", "elbow", "boom", "link", "head"].map(|name| s.part(name));
    let end = [20.0, 0.0, 0.0];
    for (a, on_a, b, on_b) in [(GROUND, O, arm, O), (GROUND, [-4.0, 0.0, 0.0], stay, O), (arm, end, elbow, O),
        (stay, end, elbow, [-4.0, 0.0, 0.0]), (elbow, O, boom, O), (elbow, [0.0, 0.0, 4.0], link, O), (boom, end, head, O),
        (link, end, head, [0.0, 0.0, 4.0])] {
        s.hinge(a, on_a, Y, b, on_b, Y);
    }
    s.drag(head, [6.0, 0.0, -2.0]);
}
