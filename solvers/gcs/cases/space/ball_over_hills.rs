use crate::space::*;

pub fn state(s: &mut Space) {
    let hills = hills(s);
    let (o, t) = (s.point("O"), s.point("T"));
    s.along(o, [1.0, 0.0, 0.0], |n| n["bx"]);
    s.along(o, [0.0, 1.0, 0.0], |n| n["by"]);
    // T is where the ball touches: it is as far from the center as the hills are
    s.say(PointOnSurface { point: t, surface: hills });
    s.say(PointSurfaceDistance { point: o, surface: hills, distance: 12.0 });
    s.distance(o, t, 12.0);
}

/// The hills, held.
pub fn hills(s: &mut Space) -> SpaceEntityId {
    let heights = [[10.0, 14.0, 6.0, 18.0, 8.0], [20.0, 34.0, 16.0, 8.0, 12.0], [8.0, 18.0, 30.0, 14.0, 22.0],
        [16.0, 6.0, 12.0, 36.0, 18.0], [10.0, 20.0, 8.0, 16.0, 12.0]];
    let rows: Vec<Vec<_>> = (0..5).map(|i| (0..5).map(|j| [25.0 * i as f64, 25.0 * j as f64, heights[i][j]]).collect()).collect();
    let mut weights = vec![1.0; 25];
    (weights[6], weights[12], weights[18]) = (2.0, 1.5, 2.0);
    let each = Spline { degree: 3, knots: vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], weights: vec![] };
    s.held_surface(&rows, SurfaceBasis { u: each.clone(), v: each, weights })
}
