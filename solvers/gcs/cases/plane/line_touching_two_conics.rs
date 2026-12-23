use crate::plane::*;

pub fn state(s: &mut Plane) {
    let parabola = s.sk.add_parabola_arc((0.0, 0.0), (0.0, 10.0), -4.0, 4.0);
    let hyperbola = s.sk.add_hyperbola_arc((30.0, 37.875), (46.0, 37.875), 12.0, -3.0, 3.0);
    let ends = [("P", parabola), ("Q", hyperbola)].map(|(name, conic)| {
        s.sk.fix_entity(conic);
        let touch = s.on(conic, s.at(name));
        s.named_point(name, touch);
        touch
    });
    let line = s.line(ends[0], ends[1]);
    for a in ends {
        s.say(TangentAt { a, b: PointRef::LineStart(line) });
    }
}
