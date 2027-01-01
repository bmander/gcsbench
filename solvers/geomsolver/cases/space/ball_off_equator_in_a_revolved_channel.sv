unit mm
use std

az := -0.5235987755982988
zh := 9.96933422547331

// The channel wall written out: the generatrix is the cubic B-spline with poles (30, 0),
// (33.5, 10), (34, 20), (33.5, 30), (30, 40) in (radius, z) on clamped uniform knots, taken
// round the z axis. `m1` has for its coordinates the second, third and fourth blending
// functions along u, as in ball_over_hills.
component Channel(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  ma := min(2 * u, 1)
  mb := max(2 * u - 1, 0)
  m1 := point hint((0.25, 0.5, 0.25))
  o distance((3 * ma * (1 - ma)^2 + 1.5 * ma^2 * (1 - ma) + ma^3 / 4) * (1 - mb)^3, along: x) m1
  o distance(1.5 * ma^2 * (1 - ma) + ma^3 * ((1 - mb)^3 / 2 + 1.5 * mb * (1 - mb)^2), along: y) m1
  o distance(ma^3 * ((1 - mb)^3 / 4 + 1.5 * mb * (1 - mb)^2 + 3 * mb^2 * (1 - mb)), along: z) m1
  r := 30mm * (1 - ma)^3 + 33.5 * m1.x + 34 * m1.y + 33.5 * m1.z + 30mm * mb^3
  h := 10 * m1.x + 20 * m1.y + 30 * m1.z + 40mm * mb^3
  p := point hint((33.75, 0, 20))
  o distance(r * cos(v * 360deg), along: x) p
  o distance(r * sin(v * 360deg), along: y) p
  o distance(h, along: z) p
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
channel := trace(Channel(o, xl, yl, zl).p over (u in (0, 1), v in (-0.25, 1.25)))

O := point hint((24.0149, -13.865, 9.96933))
T := point hint((28.2404, -16.3046, 8.87688))
azimuth := point hint((0.866, -0.5, 0))
o distance(cos(az * 1rad) * 1mm, along: xl) azimuth
o distance(sin(az * 1rad) * 1mm, along: yl) azimuth
o distance(0, along: zl) azimuth
radial := line(o, azimuth)
meridian := plane(u: radial, v: zl)
fix(origin == (0, 0, 0)) meridian
O coincident meridian
o distance(zh, along: zl) O

T coincident channel
spoke := line(T, O)
length(5) spoke
channel perpendicular(at: T) spoke
