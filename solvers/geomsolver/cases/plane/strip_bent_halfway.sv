unit mm
use std

cx := 65
cy := 40
param half: Length hint(35)

in std.front {
  O := point
  B := point
  C := point
  fix((cx, cy)) C
  bent := arc(center: O, start: std.origin, end: B) hint(r: 40)
  flat := line(B, C)
  bent tangent(at: end) flat
  std.origin distance(0, along: right) O
  length(half) bent
  length(half) flat
}
