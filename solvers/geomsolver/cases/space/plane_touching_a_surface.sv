unit mm
use std

// A NURBS surface, quadratic both ways, written out: its middle pole has the weight 2 and the rest 1,
// so its weights add to `w`.
component Saddle(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  a0 := (1 - u)^2
  a1 := 2 * u * (1 - u)
  a2 := u^2
  b0 := (1 - v)^2
  b1 := 2 * v * (1 - v)
  b2 := v^2
  w := 1 + a1 * b1
  p := point hint((80 * u, 80 * v, 10))
  o distance((80 * u + 40 * a1 * b1) / w, along: x) p
  o distance((80 * v + 40 * a1 * b1) / w, along: y) p
  o distance((a0 * (16 * b0 + 34 * b1 + 12 * b2)
            + a1 * (4 * b0 + 40 * b1 + 0 * b2)
            + a2 * (20 * b0 + 38 * b1 + 24 * b2)) / w, along: z) p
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
saddle := trace(Saddle(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))

a := point
b := point
fix((95, 20, 23.825)) a
fix((10, 100, 15.45)) b
T := point hint((50, 30, 20))
N := point hint((50, 30, 50))
T coincident saddle
saddle tangent(at: T) line(T, a)
saddle tangent(at: T) line(T, b)
pole := line(T, N)
length(30) pole
saddle perpendicular(at: T) pole
