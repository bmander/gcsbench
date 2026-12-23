use crate::assembly::*;

pub fn state(s: &mut Assembly) {
    let [shaft, crown, left, right, spider] = ["shaft", "crown", "left", "right", "spider"].map(|name| s.part(name));
    let (about_x, about_y, about_z) = (frame(O, X, Y), frame(O, Y, Z), frame(O, Z, X));
    let of_shaft = s.joint(Joint::Revolute, GROUND, about_y, shaft, about_y);
    let of_crown = s.joint(Joint::Revolute, GROUND, about_x, crown, about_x);
    let of_right = s.joint(Joint::Revolute, GROUND, about_x, right, about_x);
    s.joint(Joint::Revolute, GROUND, about_x, left, about_x);
    // the spider, and both half axles as they are seen from the crown
    let [of_spider, from_left, from_right] = [(spider, about_z), (left, about_x), (right, about_x)]
        .map(|(part, about)| s.joint(Joint::Revolute, crown, about, part, about));
    // of bevel gears it matters which way each axis is taken: the shaft drives the crown the same way about these two
    let mesh = |joint1, joint2, teeth, internal| Constraint::new(ConstraintKind::Gear { joint1, joint2, teeth, internal, phase: 0.0 });
    s.say(mesh(of_shaft, of_crown, [11, 41], true));
    s.say(mesh(from_left, of_spider, [16, 10], true));
    s.say(mesh(from_right, of_spider, [16, 10], false));
    s.drive(of_shaft, Coordinate::Angle, |n| n["g"]);
    s.drive(of_right, Coordinate::Angle, |n| n["r"]);
}
