use crate::space::*;

pub fn state(s: &mut Space) {
    let bumps = [
        ("P", 0.0, 0.0, [[14.0, 12.0, 19.0], [20.0, 52.0, 17.0], [22.0, 18.0, 15.0]]),
        ("Q", 70.0, 10.0, [[18.0, 21.0, 24.0], [27.0, 58.0, 24.0], [27.0, 27.0, 19.0]]),
        ("R", 30.0, 70.0, [[15.0, 10.0, 17.0], [20.0, 51.0, 21.0], [21.0, 19.0, 9.0]]),
    ];
    // the plate is z = height + a x + b y
    let [height, a, b] = [s.at("P")[2], 0.0, 0.0].map(|start| s.number(start));
    for (name, x, y, heights) in bumps {
        let rows = [0, 1, 2].map(|i| [0, 1, 2].map(|j| [x + 20.0 * i as f64, y + 20.0 * j as f64, heights[i][j]]));
        let touch = s.point(name);
        let (u, v) = (s.number((s.at(name)[0] - x) / 40.0), s.number((s.at(name)[1] - y) / 40.0));
        let [at, by_u, by_v] = patch(&rows, crate::space_line_touching_a_surface::ONE_HEAVY, &u, &v);
        s.put(touch, at.clone());
        s.comes_to(at[2].clone() - a.clone() * at[0].clone() - b.clone() * at[1].clone() - height.clone(), 0.0);
        for along in [by_u, by_v] {
            s.comes_to(along[2].clone() - a.clone() * along[0].clone() - b.clone() * along[1].clone(), 0.0);
        }
    }
}
