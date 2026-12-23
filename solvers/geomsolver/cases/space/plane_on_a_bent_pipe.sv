unit mm
use std

component Middle(o: point, x: line, y: line, z: line, u: Scalar) {
  b0 := (1 - u)^4
  b1 := 4 * u * (1 - u)^3
  b2 := 6 * u^2 * (1 - u)^2
  b3 := 4 * u^3 * (1 - u)
  b4 := u^4
  p := point hint((100 * u, 20, 20))
  o distance(20 * b1 + 45 * b2 + 70 * b3 + 100 * b4, along: x) p
  o distance(-0.336 * b0 + 15.6 * b1 + 60.848 * b2 + 10.8 * b3 + 42.864 * b4, along: y) p
  o distance(1.152 * b0 + 35.8 * b1 + 5.664 * b2 + 34.4 * b3 + 13.752 * b4, along: z) p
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
middle := trace(Middle(o, xl, yl, zl).p over u in (0, 1))

post := point
fix((40, 52, 36)) post
S1 := point
T1 := point
S2 := point
T2 := point
S1 coincident middle
S2 coincident middle
r1 := line(S1, T1)
r2 := line(S2, T2)
length(8) r1
length(8) r2
r1 parallel(sense: same) r2
m1 := point
m2 := point
along1 := line(S1, m1)
along2 := line(S2, m2)
length(10) along1
length(10) along2
middle tangent(at: S1) along1
middle tangent(at: S2) along2
r1 perpendicular along1
r2 perpendicular along2
across := line(T1, T2)
r1 perpendicular across
r1 perpendicular (line(T1, post))
