// The string is drawn from above, and unrolled: there it is one straight line.
unit mm
use std

bx := 10
by := 24
bz := 30
// how far round the pipe it goes, and how high it is where it meets the pipe and where it leaves it
param round: Length hint(15.7)
param low: Length hint(11)
param high: Length hint(19)

in std.top {
  o := point
  a := point
  b := point
  fix((0, 0)) o
  fix((-24, -10)) a
  fix((bx, by)) b
  p := point hint((0, -10))
  q := point hint((10, 0))
  first := line(a, p)
  last := line(q, b)
  to_p := line(o, p)
  to_q := line(o, q)
  length(10) to_p
  length(10) to_q
  first perpendicular to_p
  last perpendicular to_q
  to_p angle(round / 10mm * 1rad) to_q
}
in std.front {
  // unrolled: along, how far the string has gone seen from above, and up, how high it is
  s := point
  sp := point hint((24, 11))
  sq := point hint((39.7, 19))
  e := point hint((63.7, 30))
  fix((0, 0)) s
  s distance(24, along: right) sp
  sp distance(round, along: right) sq
  sq distance(24, along: right) e
  s distance(low, along: up) sp
  s distance(high, along: up) sq
  s distance(bz, along: up) e
  string := line(s, e)
  sp coincident string
  sq coincident string
}
P := point
Q := point
p distance(0, along: std.x) P
p distance(0, along: std.y) P
q distance(0, along: std.x) Q
q distance(0, along: std.y) Q
std.origin distance(low, along: std.z) P
std.origin distance(high, along: std.z) Q
