use crate::plane::*;

pub fn state(s: &mut Plane) {
    three_in_a_triangle(s);
}

/// Three circles in a triangle, each touching two of its sides and the other two circles.
pub fn three_in_a_triangle(s: &mut Plane) {
    let corners = ["A", "B", "C"].map(|name| s.fixed(name));
    let sides = [0, 1, 2].map(|i| s.line(corners[i], corners[(i + 1) % 3]));
    let circles = [("P", "r1"), ("Q", "r2"), ("R", "r3")].map(|(center, radius)| {
        let center = s.point(center);
        s.found(center, radius)
    });
    for i in 0..3 {
        // it touches the sides that meet in its corner, and is inside the third
        for line in [sides[i], sides[(i + 2) % 3]] {
            s.say(CircleLineDistance { circle: circles[i], line, left: true, distance: 0.0, far: false });
        }
        let inside = CircleLineDistance { circle: circles[i], line: sides[(i + 1) % 3], left: true, distance: 0.0, far: false };
        let inside = s.say(inside);
        s.sk.set_constraint_limits(inside, Some((0.0, f64::INFINITY)));
        s.touch(circles[i], circles[(i + 1) % 3]);
    }
}
