unit mm
use std

bx := 76.38320651526597
by := 48.632972735043715

// A NURBS surface, cubic both ways with a knot at a half, written out. The point `m1` has for its
// coordinates the second, third and fourth of the blending functions along u, and `n1` those along v:
// as numbers they would make the last rows longer than an expression may be. The weights add to `w`.
component Hills(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  ma := min(2 * u, 1)
  mb := max(2 * u - 1, 0)
  m1 := point hint((0.25, 0.5, 0.25))
  o distance((3 * ma * (1 - ma)^2 + 1.5 * ma^2 * (1 - ma) + ma^3 / 4) * (1 - mb)^3, along: x) m1
  o distance(1.5 * ma^2 * (1 - ma) + ma^3 * ((1 - mb)^3 / 2 + 1.5 * mb * (1 - mb)^2), along: y) m1
  o distance(ma^3 * ((1 - mb)^3 / 4 + 1.5 * mb * (1 - mb)^2 + 3 * mb^2 * (1 - mb)), along: z) m1
  na := min(2 * v, 1)
  nb := max(2 * v - 1, 0)
  n1 := point hint((0.25, 0.5, 0.25))
  o distance((3 * na * (1 - na)^2 + 1.5 * na^2 * (1 - na) + na^3 / 4) * (1 - nb)^3, along: x) n1
  o distance(1.5 * na^2 * (1 - na) + na^3 * ((1 - nb)^3 / 2 + 1.5 * nb * (1 - nb)^2), along: y) n1
  o distance(na^3 * ((1 - nb)^3 / 4 + 1.5 * nb * (1 - nb)^2 + 3 * nb^2 * (1 - nb)), along: z) n1
  heavy1 := m1.x * n1.x
  heavy2 := 0.5 * m1.y * n1.y
  heavy3 := m1.z * n1.z
  w := 1 + heavy1 + heavy2 + heavy3
  r0 := 10 * (1 - na)^3 + 14 * n1.x + 6 * n1.y + 18 * n1.z + 8 * nb^3
  r1 := 20 * (1 - na)^3 + 68 * n1.x + 16 * n1.y + 8 * n1.z + 12 * nb^3
  r2 := 8 * (1 - na)^3 + 18 * n1.x + 45 * n1.y + 14 * n1.z + 22 * nb^3
  r3 := 16 * (1 - na)^3 + 6 * n1.x + 12 * n1.y + 72 * n1.z + 18 * nb^3
  r4 := 10 * (1 - na)^3 + 20 * n1.x + 8 * n1.y + 16 * n1.z + 12 * nb^3
  p := point hint((100 * u, 100 * v, 18))
  o distance((25 * m1.x + 50 * m1.y + 75 * m1.z + 100 * mb^3 + 25 * heavy1 + 50 * heavy2 + 75 * heavy3) / w, along: x) p
  o distance((25 * n1.x + 50 * n1.y + 75 * n1.z + 100 * nb^3 + 25 * heavy1 + 50 * heavy2 + 75 * heavy3) / w, along: y) p
  o distance(((1 - ma)^3 * r0 + m1.x * r1 + m1.y * r2 + m1.z * r3 + mb^3 * r4) / w, along: z) p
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
hills := trace(Hills(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))

O := point hint((76.4, 48.6, 30.8))
T := point hint((74.1, 53.0, 19.8))
o distance(bx, along: xl) O
o distance(by, along: yl) O
T coincident hills
spoke := line(T, O)
length(12) spoke
hills perpendicular(at: T) spoke
