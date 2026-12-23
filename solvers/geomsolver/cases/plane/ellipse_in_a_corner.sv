unit mm
use std
use std.shapes

phi := 0

in std.front {
  C := point hint((50, 30))
  A := point hint((100, 30))
  B := point hint((50, 60))
  P := point hint((50, 0))
  Q := point hint((0, 30))
  long := line(C, A)
  short := line(C, B)
  length(50) long
  length(30) short
  east := point
  fix((60, 0)) east
  north := point
  fix((0, 60)) north
  ground := line(std.origin, east)
  wall := line(std.origin, north)
  ground angle(phi * 180 / pi) long
  long perpendicular(sense: ccw) short
}
rim := trace(std.shapes.Ellipse(C, a: 50, b: 30, tilt: phi * 180 / pi).p over u in (0deg, 360deg))
P coincident rim
Q coincident rim
P coincident std.x
Q coincident std.z
rim tangent(at: P) ground
rim tangent(at: Q) wall
