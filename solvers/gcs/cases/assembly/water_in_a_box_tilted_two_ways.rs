use crate::space::*;

pub fn state(s: &mut Space) {
    let part = s.part("box");
    let [o, x, y, _] = part.marks;
    let origin = s.origin();
    s.say(Coincident(o, origin));
    for (k, way) in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().enumerate() {
        s.along(x, way, move |n| 10.0 * [n["b"].cos(), 0.0, n["b"].sin()][k]);
        s.along(y, way, move |n| 10.0 * [-n["a"].sin() * n["b"].sin(), n["a"].cos(), n["a"].sin() * n["b"].cos()][k]);
    }
    // the surface, and how high the far end of each edge from the lowest corner is
    let place = s.sk.params_snapshot().len();
    s.named("h", move |sk| vec![sk.params_snapshot()[place]]);
    let surface = s.number(s.start["h"][0]);
    let reach = [[60.0, 0.0, 0.0], [0.0, 40.0, 0.0], [0.0, 0.0, 50.0]].map(|end| part.along(&end.map(Expr::from))[2].clone());
    let [p, q, r] = reach.clone();
    let near = {
        let turn = &s.start["box"];
        let (w, i, j, k) = (turn[3], turn[4], turn[5], turn[6]);
        [60.0 * 2.0 * (i * k - w * j), 40.0 * 2.0 * (j * k + w * i), 50.0 * (1.0 - 2.0 * (i * i + j * j))]
    };
    let h = s.start["h"][0];
    // how far under water a corner is, or nothing: it is that less how far it is over the water, and one of the two is nothing
    let mut under = |corner: Expr, start: f64| {
        let [wet, dry] = [(h - start).max(0.0), (start - h).max(0.0)].map(|start| {
            let variable = s.sk.add_variable(start);
            let index = s.say(VariableValue { variable, value: start });
            s.sk.set_constraint_limits(index, Some((0.0, f64::INFINITY)));
            Expr::var(variable)
        });
        s.comes_to(surface.clone() - corner - wet.clone() + dry.clone(), 0.0);
        s.comes_to(wet.clone() * dry / 50.0, 0.0);
        wet.powi(3)
    };
    let mut volume = surface.clone().powi(3);
    for (k, end) in reach.iter().enumerate() {
        let next = (k + 1) % 3;
        volume = volume - under(end.clone(), near[k]) + under(end.clone() + reach[next].clone(), near[k] + near[next]);
    }
    s.comes_to_given(volume * 20000.0 / (p * q * r) / 2400.0, |n| n["v"] / 2400.0);
}
