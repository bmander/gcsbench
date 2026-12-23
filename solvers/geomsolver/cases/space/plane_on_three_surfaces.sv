unit mm
use std

// A NURBS surface, quadratic both ways, written out: its middle pole has the weight 2 and the rest 1,
// so its weights add to `w`.
component One(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  a0 := (1 - u)^2
  a1 := 2 * u * (1 - u)
  a2 := u^2
  b0 := (1 - v)^2
  b1 := 2 * v * (1 - v)
  b2 := v^2
  w := 1 + a1 * b1
  p := point hint((40 * u, 40 * v, 26))
  o distance((40 * u + 20 * a1 * b1) / w, along: x) p
  o distance((40 * v + 20 * a1 * b1) / w, along: y) p
  o distance((a0 * (14 * b0 + 12 * b1 + 19 * b2)
            + a1 * (20 * b0 + 104 * b1 + 17 * b2)
            + a2 * (22 * b0 + 18 * b1 + 15 * b2)) / w, along: z) p
}
// A NURBS surface, quadratic both ways, written out: its middle pole has the weight 2 and the rest 1,
// so its weights add to `w`.
component Two(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  a0 := (1 - u)^2
  a1 := 2 * u * (1 - u)
  a2 := u^2
  b0 := (1 - v)^2
  b1 := 2 * v * (1 - v)
  b2 := v^2
  w := 1 + a1 * b1
  p := point hint((70 + 40 * u, 10 + 40 * v, 29))
  o distance((70 + 40 * u + 90 * a1 * b1) / w, along: x) p
  o distance((10 + 40 * v + 30 * a1 * b1) / w, along: y) p
  o distance((a0 * (18 * b0 + 21 * b1 + 24 * b2)
            + a1 * (27 * b0 + 116 * b1 + 24 * b2)
            + a2 * (27 * b0 + 27 * b1 + 19 * b2)) / w, along: z) p
}
// A NURBS surface, quadratic both ways, written out: its middle pole has the weight 2 and the rest 1,
// so its weights add to `w`.
component Three(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  a0 := (1 - u)^2
  a1 := 2 * u * (1 - u)
  a2 := u^2
  b0 := (1 - v)^2
  b1 := 2 * v * (1 - v)
  b2 := v^2
  w := 1 + a1 * b1
  p := point hint((30 + 40 * u, 70 + 40 * v, 25))
  o distance((30 + 40 * u + 50 * a1 * b1) / w, along: x) p
  o distance((70 + 40 * v + 90 * a1 * b1) / w, along: y) p
  o distance((a0 * (15 * b0 + 10 * b1 + 17 * b2)
            + a1 * (20 * b0 + 102 * b1 + 21 * b2)
            + a2 * (21 * b0 + 19 * b1 + 9 * b2)) / w, along: z) p
}

o := point
fix((0, 0, 0)) o
ex := point
ey := point
ez := point
fix((1, 0, 0)) ex
fix((0, 1, 0)) ey
fix((0, 0, 1)) ez
xl := line(o, ex)
yl := line(o, ey)
zl := line(o, ez)
one := trace(One(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))
two := trace(Two(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))
three := trace(Three(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))

P := point hint((25, 15, 30))
Q := point hint((85, 34, 36))
R := point hint((56, 86, 29))
P coincident one
Q coincident two
R coincident three
pq := line(P, Q)
qr := line(Q, R)
rp := line(R, P)
one tangent(at: P) pq
one tangent(at: P) rp
two tangent(at: Q) pq
two tangent(at: Q) qr
three tangent(at: R) qr
three tangent(at: R) rp
