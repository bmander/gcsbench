// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

px := 20.689655172413794
py := 0.0

// The top of the workpiece, a NURBS surface written out in the table's own frame: its middle pole has the
// weight 2 and the rest 1, so its weights add to `w`.
component Work(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  a0 := (1 - u)^2
  a1 := 2 * u * (1 - u)
  a2 := u^2
  b0 := (1 - v)^2
  b1 := 2 * v * (1 - v)
  b2 := v^2
  w := 1 + a1 * b1
  p := point hint((80 * u - 40, 80 * v - 40, 0))
  o distance((80 * u - 40) / w, along: x) p
  o distance((80 * v - 40) / w, along: y) p
  o distance((a0 * (4 * b0 + 12 * b1 + 8 * b2)
            + a1 * (16 * b0 + 100 * b1 + 12 * b2)
            + a2 * (6 * b0 + 14 * b1 + 2 * b2)) / w, along: z) p
}
component Cradle() {
  in std.top {
    middle := point
    fix((0, 0)) middle
  }
  bearing := point hint((0, 8.787, -17.966))
  std.origin distance(0, along: std.x) bearing
  std.origin distance(0, along: std.y) bearing
  std.origin distance(-20, along: std.z) bearing
}
component Table() {
  east := point hint((0.094, 9.682, -17.529))
  north := point hint((-0.996, 8.872, -17.925))
  above := point hint((0, 8.348, -17.068))
  std.origin distance(1, along: std.x) east
  std.origin distance(0, along: std.y) east
  std.origin distance(0, along: std.z) east
  std.origin distance(0, along: std.x) north
  std.origin distance(1, along: std.y) north
  std.origin distance(0, along: std.z) north
  std.origin distance(0, along: std.x) above
  std.origin distance(0, along: std.y) above
  std.origin distance(1, along: std.z) above
  x := line(std.origin, east)
  y := line(std.origin, north)
  z := line(std.origin, above)
}
component Tool() {
  in std.top {
    tip := point
    fix((0, 0)) tip
  }
}
cradle := Cradle()
table := Table()
tool := Tool()
work := trace(Work(table.std.origin, table.x, table.y, table.z).p over (u in (0, 1), v in (0, 1)))

// the cradle on its bearings
cradle.std.origin coincident std.origin
cradle.std.x parallel(sense: same) std.x
// the table on the cradle
table.std.origin coincident cradle.bearing
table.std.z parallel(sense: same) cradle.std.z
// the tool upright, its tip on the work
tool.std.x parallel(sense: same) std.x
tool.std.z parallel(sense: same) std.z
T := point hint((1.9, 18.1, 9.9))
tool.std.origin coincident T
T coincident work
table.std.origin distance(px, along: table.std.x) T
table.std.origin distance(py, along: table.std.y) T
// and the work square to it
over := point hint((1.9, 18.1, 19.9))
upright := line(T, over)
T distance(0, along: std.x) over
T distance(0, along: std.y) over
T distance(10, along: std.z) over
work perpendicular(at: T) upright
