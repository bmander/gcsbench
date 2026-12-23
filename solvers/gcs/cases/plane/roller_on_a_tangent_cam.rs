use crate::plane::*;

pub fn state(s: &mut Plane) {
    // the outline is one curve, drawn with the nose to the right, and turned about the origin; it goes round twice, as
    // a place on it does not go on from its end to its start
    let drawn = outline();
    let cam = s.sk.add_nurbs(drawn.0, &drawn.1);
    s.sk.fix_entity(cam);
    let nose = s.held(45.0, 0.0);
    let origin = s.origin();
    let quarter = std::f64::consts::FRAC_PI_2;
    let turn = gcs::By::Turn { about: origin, angle_rad: -quarter };
    let (turned, by) = s.sk.add_copy(cam, turn);
    s.give(by, move |n| n["t"] - quarter);
    let (n, by) = s.sk.add_copy(id(nose), turn);
    s.give(by, move |n| n["t"] - quarter);
    s.named_point("N", PointRef::Point(n));
    let f = s.point("F");
    s.x(f, 0.0);
    let t = s.on(turned, s.at("T"));
    s.named_point("T", t);
    let out = s.line(t, f);
    s.say(LineLength { line: out, length: 10.0 });
    s.say(NormalAt { a: t, b: PointRef::LineStart(out) });
}

/// Arcs about the origin and about (45, 0) and the two lines that touch both, anticlockwise and twice.
fn outline() -> (Spline, Vec<(f64, f64)>) {
    let lean = (22.0f64 / 45.0).acos();
    let round = std::f64::consts::TAU;
    let at = |x: f64, radius: f64, angle: f64| (x + radius * angle.cos(), radius * angle.sin());
    let (mut poles, mut weights) = (vec![at(45.0, 8.0, -lean)], vec![1.0]);
    for _ in 0..2 {
        for (x, radius, from, to, pieces, next) in [(45.0, 8.0, -lean, lean, 2, at(0.0, 30.0, lean)),
            (0.0, 30.0, lean, round - lean, 3, at(45.0, 8.0, -lean))] {
            let half: f64 = (to - from) / pieces as f64 / 2.0;
            for k in 0..pieces {
                let middle = from + (2 * k + 1) as f64 * half;
                poles.extend([at(x, radius / half.cos(), middle), at(x, radius, middle + half)]);
                weights.extend([half.cos(), 1.0]);
            }
            let last = poles[poles.len() - 1];
            poles.extend([((last.0 + next.0) / 2.0, (last.1 + next.1) / 2.0), next]);
            weights.extend([1.0, 1.0]);
        }
    }
    // knots as far apart as makes it run at one speed where two pieces meet
    let mut knots = vec![0.0, 0.0, 0.0];
    for k in (0..poles.len() - 1).step_by(2) {
        let (p, q) = (poles[k], poles[k + 1]);
        let next = knots[knots.len() - 1] + 2.0 * weights[k + 1] * (q.0 - p.0).hypot(q.1 - p.1);
        knots.extend([next, next]);
    }
    knots.push(knots[knots.len() - 1]);
    (Spline { degree: 2, knots, weights }, poles)
}
