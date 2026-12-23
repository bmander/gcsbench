use crate::plane::*;

pub fn state(s: &mut Plane) {
    // the hull is one rigid shape, with the corners of its bottom and of its deck
    let (k, d) = (s.point("K"), s.point("D"));
    let (kx, ky) = s.at("K");
    let [port, starboard, port_deck, starboard_deck, own] =
        [(-40.0, 0.0), (40.0, 0.0), (-40.0, 40.0), (40.0, 40.0), (0.0, 15.0)].map(|(x, y)| s.helper(kx + x, ky + y));
    let hull = [k, d, port, starboard, port_deck, starboard_deck, own].map(|p| id(p));
    s.sk.add_rigid(&hull);
    s.x(k, 0.0);
    let middle = s.line(k, d);
    let [bottom, deck] = [(port, starboard), (port_deck, starboard_deck)].map(|(a, b)| s.line(a, b));
    let [to_starboard, to_port] = [(starboard, starboard_deck), (port, port_deck)].map(|(a, b)| s.line(a, b));
    // the water's surface, and how deep the box is in it on either side
    let (u, v) = (s.point("U"), s.point("V"));
    s.y(u, 0.0);
    s.y(v, 0.0);
    s.say(PointOnLine { point: u, line: to_starboard });
    s.say(PointOnLine { point: v, line: to_port });
    let a = s.measured(PointLineDistance { point: u, line: bottom, distance: 0.0 });
    let b = s.measured(PointLineDistance { point: v, line: bottom, distance: 0.0 });
    // the area under water, a trapezoid 80 wide
    let area = s.sk.add_variable(1600.0);
    s.say(VariableValue { variable: area, value: 1600.0 });
    s.equation(VariableValue { variable: area, value: 0.0 }, 40.0 * (a.clone() + b.clone()));
    // its center
    let center = s.helper(0.0, ky + 10.0);
    s.equation(PointLineDistance { point: center, line: middle, distance: 0.0 },
        -40.0 / 3.0 * (a.clone() - b.clone()) / (a.clone() + b.clone()));
    s.equation(PointLineDistance { point: center, line: bottom, distance: 0.0 },
        (a.clone().powi(2) + a.clone() * b.clone() + b.clone().powi(2)) / (3.0 * (a + b)));
    // the load on the deck, and the center of mass above or below that of the water pushed aside
    let load = s.helper(kx, ky + 40.0);
    s.say(PointOnLine { point: load, line: deck });
    s.given(PointLineDistance { point: load, line: middle, distance: 0.0 }, |n| -n["c"]);
    let mass = s.helper(kx, ky + 20.0);
    s.say(Centroid { point: mass, of: vec![own, load], weights: vec![4.0, 1.0] });
    s.say(VerticalPoints(mass, center));
}
