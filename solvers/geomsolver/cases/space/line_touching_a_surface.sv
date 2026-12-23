unit mm
use std

// A NURBS surface, quadratic both ways, written out: its middle pole has the weight 2 and the rest 1,
// so its weights add to `w`.
component Hill(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  a0 := (1 - u)^2
  a1 := 2 * u * (1 - u)
  a2 := u^2
  b0 := (1 - v)^2
  b1 := 2 * v * (1 - v)
  b2 := v^2
  w := 1 + a1 * b1
  p := point hint((80 * u, 80 * v, 29))
  o distance((80 * u + 40 * a1 * b1) / w, along: x) p
  o distance((80 * v + 40 * a1 * b1) / w, along: y) p
  o distance((a0 * (10 * b0 + 22 * b1 + 6 * b2)
            + a1 * (24 * b0 + 116 * b1 + 18 * b2)
            + a2 * (4 * b0 + 20 * b1 + 12 * b2)) / w, along: z) p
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
hill := trace(Hill(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))

A := point
b := point
c := point
fix((-10, 20, 34.325)) A
fix((65, 86, 62.3)) b
fix((90, 36, 12.3)) c
X := point hint((75, 66, 42.3))
T := point hint((30, 50, 33))
sight := line(A, X)
X coincident line(b, c)
T coincident hill
T coincident sight
hill tangent(at: T) sight
