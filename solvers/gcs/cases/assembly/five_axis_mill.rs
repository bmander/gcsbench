use crate::space::*;

pub fn state(s: &mut Space) {
    let (cradle, table, tip) = (s.part("cradle"), s.part("table"), s.point("T"));
    s.named("tool", move |sk| {
        let (x, y, z) = sk.point_position(tip).unwrap();
        vec![x, y, z, 1.0, 0.0, 0.0, 0.0]
    });
    let number = Expr::from;
    s.put(cradle.marks[0], [0.0, 0.0, 0.0].map(number));
    s.put(cradle.marks[1], [10.0, 0.0, 0.0].map(number));
    s.put(table.marks[0], cradle.place(&[0.0, 0.0, -20.0].map(number)));
    s.put(table.marks[3], cradle.place(&[0.0, 0.0, -10.0].map(number)));
    let work = [
        [[-40.0, -40.0, 4.0], [-40.0, 0.0, 12.0], [-40.0, 40.0, 8.0]],
        [[0.0, -40.0, 16.0], [0.0, 0.0, 50.0], [0.0, 40.0, 12.0]],
        [[40.0, -40.0, 6.0], [40.0, 0.0, 14.0], [40.0, 40.0, 2.0]],
    ];
    // where on the patch T is drawn, as the poles are evenly apart
    let drawn = table.own(s, "T");
    let (u, v) = (s.number(0.5 + drawn[0] / 80.0), s.number(0.5 + drawn[1] / 80.0));
    let [at, by_u, by_v] = patch(&work, crate::space_line_touching_a_surface::ONE_HEAVY, &u, &v);
    s.comes_to_given(at[0].clone(), |n| n["px"]);
    s.comes_to_given(at[1].clone(), |n| n["py"]);
    s.put(tip, table.place(&at));
    for way in [by_u, by_v] {
        s.comes_to(table.along(&way)[2].clone(), 0.0);
    }
}
