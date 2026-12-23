use crate::plane::*;

pub fn state(s: &mut Plane) {
    let names: Vec<_> = (0..7).map(|i| format!("P{i}")).collect();
    let at: Vec<_> = names.iter().map(|name| s.at(name)).collect();
    let center = s.at("O");
    for name in names.iter().map(String::as_str).chain(["O"]) {
        s.fixed(name);
    }
    let mut outside: Vec<_> = (0..5).map(|i| s.held_line(at[i], at[i + 1])).collect();
    let quarter = std::f64::consts::FRAC_PI_2;
    let round = s.sk.add_arc(center.0, center.1, 24.0, quarter, 2.0 * quarter);
    s.sk.fix_entity(round);
    outside.push(round);
    outside.push(s.held_line(at[6], at[0]));
    let wall = s.sk.add_variable(s.start["Q0"][1]);
    let inside = s.sk.add_offset(&outside, Expr::var(wall));
    for i in 0..7 {
        let piece = inside[i].0;
        s.named_point(&format!("Q{i}"), if i == 5 { PointRef::ArcStart(piece) } else { PointRef::LineStart(piece) });
    }
    s.given(LineLength { line: inside[0].0, length: 0.0 }, |n| n["inside"]);
}
