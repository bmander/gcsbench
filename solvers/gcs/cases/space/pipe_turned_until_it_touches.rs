use crate::space::*;

pub fn state(s: &mut Space) {
    let held = [[75.0, -10.0, -40.0], [65.0, 10.0, 20.0], [35.0, 70.0, 40.0]];
    let arm = [[0.0, 0.0, 29.0], [67.2, -25.4, 23.0], [88.0, -66.0, 9.0]];
    let (p, q) = (s.point("P"), s.point("Q"));
    let place = s.sk.params_snapshot().len();
    s.named("a", move |sk| vec![sk.params_snapshot()[place]]);
    let turn = s.number(0.0);
    let (cos, sin) = (turn.clone().cos(), turn.sin());
    let [(at_p, along_p), (at_q, along_q)] = [("P", held), ("Q", arm)].map(|(name, poles)| {
        let t = s.number(drawn_at(&poles, &[1.0; 3], s.at(name)));
        let [at, along, _] = bezier(&poles, &[1.0; 3], &t);
        (at, along)
    });
    let turned = |[x, y, z]: [Expr; 3]| {
        [x.clone() * cos.clone() - y.clone() * sin.clone(), x * sin.clone() + y * cos.clone(), z]
    };
    let (at_q, along_q) = (turned(at_q), turned(along_q));
    s.put(p, at_p.clone());
    s.put(q, at_q.clone());
    s.distance(p, q, 15.0);
    let across = way(&at_p, &at_q);
    s.comes_to(dot(&across, &along_p) / 100.0, 0.0);
    s.comes_to(dot(&across, &along_q) / 100.0, 0.0);
}
