use crate::plane::*;

pub fn state(s: &mut Plane) {
    let h = s.point("H");
    s.y(h, 20.0);
    let rim = s.found(h, "r");
    let r = s.measured(Radius { circle: rim, radius: 0.0 });
    let hole = std::f64::consts::PI * r.powi(2);
    let o = s.origin();
    // about each axis, the moment of the plate less that of the hole is the rest's, at the pin
    let x = s.measured(DistanceX { p1: h, p2: o, distance: 0.0 });
    let y = s.measured(DistanceY { p1: h, p2: o, distance: 0.0 });
    for (at, whole, pin) in [(x, 50.0, 49.0), (y, 30.0, 30.5)] {
        let balance = s.sk.add_variable(pin);
        s.say(VariableValue { variable: balance, value: pin });
        s.equation(VariableValue { variable: balance, value: 0.0 },
            (6000.0 * whole - hole.clone() * at) / (6000.0 - hole.clone()));
    }
}
