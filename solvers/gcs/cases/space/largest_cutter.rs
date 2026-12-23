use crate::space::*;

pub fn state(s: &mut Space) {
    let (t, o) = (s.point("T"), s.point("O"));
    // the hollow's height over the grid is written out, with its slopes and how those change
    let heights = [[-38.38, 38.3, 43.7], [-25.5, -29.46, 10.5], [101.3, 16.7, 91.22]];
    let [x, y, _] = s.at("T");
    let (u, v) = (s.number(x / 80.0), s.number(y / 60.0));
    let along = |t: &Expr| {
        let rest = 1.0 - t.clone();
        [[rest.clone().powi(2), 2.0 * t.clone() * rest.clone(), t.clone().powi(2)],
            [-2.0 * rest.clone(), 2.0 * rest - 2.0 * t.clone(), 2.0 * t.clone()],
            [2.0, -4.0, 2.0].map(Expr::from)]
    };
    let (across, up) = (along(&u), along(&v));
    let height = |i: usize, j: usize| {
        let mut sum = Expr::from(0.0);
        for a in 0..3 {
            for b in 0..3 {
                sum = sum + heights[a][b] * across[i][a].clone() * up[j][b].clone();
            }
        }
        sum / (80f64.powi(i as i32) * 60f64.powi(j as i32))
    };
    let at = [80.0 * u.clone(), 60.0 * v.clone(), height(0, 0)];
    s.put(t, at.clone());
    s.off(t, [0.0, 1.0, 0.0], 30.0);
    let (p, q) = (height(1, 0), height(0, 1));
    let long = (1.0 + p.clone().powi(2) + q.clone().powi(2)).sqrt();
    let normal = [-p.clone() / long.clone(), -q.clone() / long.clone(), 1.0 / long.clone()];
    s.put(o, [0, 1, 2].map(|k| at[k].clone() + 25.0 * normal[k].clone()));
    // a ball of radius 25 fits the hollow just so one way: the difference of the two second forms has no more than one rank
    let ball = long / 25.0;
    let xx = height(2, 0) - ball.clone() * (1.0 + p.clone().powi(2));
    let yy = height(0, 2) - ball.clone() * (1.0 + q.clone().powi(2));
    let xy = height(1, 1) - ball * p * q;
    s.comes_to(1000.0 * (xx * yy - xy.powi(2)), 0.0);
}
