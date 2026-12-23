unit mm
use std

// one length is the solve's, and the equations give the others by it
param b: Length hint(24)
a := 2 * b - 22mm
c := 84mm - a - b

in std.front {
  A := point
  B := point
  C := point
  fix((0, 0)) A
  B coincident std.x
  A distance(c) B
  B distance(a) C
  C distance(b) A
  A distance(c - 4mm, along: up) C
}
