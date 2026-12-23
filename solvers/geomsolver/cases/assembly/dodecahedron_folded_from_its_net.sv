// Each face is an instance standing in a frame of its own, with its corners drawn on it.
unit mm
use std

component Pentagon() {
  in std.top {
    out := 10 / sin(36)
    repeat 5 as i {
      c := point hint((out * cos(72 * i - 36), out * sin(72 * i - 36)))
      fix(x == out * cos(72 * i - 36), y == out * sin(72 * i - 36)) c
    }
  }
}
f0 := Pentagon()
f1 := Pentagon()
f2 := Pentagon()
f3 := Pentagon()
f4 := Pentagon()
f5 := Pentagon()
f6 := Pentagon()
f7 := Pentagon()
f8 := Pentagon()
f9 := Pentagon()
f10 := Pentagon()
f11 := Pentagon()

f0.std.origin coincident std.origin
f0.std.x parallel(sense: same) std.x
f0.std.z parallel(sense: same) std.z
// the middle of each
o1 := point
o1 coincident f1.std.origin
o2 := point
o2 coincident f2.std.origin
o3 := point
o3 coincident f3.std.origin
o4 := point
o4 coincident f4.std.origin
o5 := point
o5 coincident f5.std.origin
o6 := point
o6 coincident f6.std.origin
o7 := point
o7 coincident f7.std.origin
o8 := point
o8 coincident f8.std.origin
o9 := point
o9 coincident f9.std.origin
o10 := point
o10 coincident f10.std.origin
o11 := point
o11 coincident f11.std.origin

// the hinges
f0.c[0] coincident f1.c[1]
f0.c[1] coincident f1.c[0]
f0.c[1] coincident f2.c[1]
f0.c[2] coincident f2.c[0]
f0.c[2] coincident f3.c[1]
f0.c[3] coincident f3.c[0]
f0.c[3] coincident f4.c[1]
f0.c[4] coincident f4.c[0]
f0.c[4] coincident f5.c[1]
f0.c[0] coincident f5.c[0]
f1.c[2] coincident f6.c[1]
f1.c[3] coincident f6.c[0]
f6.c[3] coincident f7.c[1]
f6.c[4] coincident f7.c[0]
f7.c[1] coincident f8.c[1]
f7.c[2] coincident f8.c[0]
f7.c[2] coincident f9.c[1]
f7.c[3] coincident f9.c[0]
f7.c[3] coincident f10.c[1]
f7.c[4] coincident f10.c[0]
f7.c[4] coincident f11.c[1]
f7.c[0] coincident f11.c[0]

// the edges that meet when it is closed
f1.c[4] coincident f2.c[2]
f1.c[0] coincident f2.c[1]
f1.c[1] coincident f5.c[0]
f1.c[2] coincident f5.c[4]
f1.c[3] coincident f11.c[4]
f1.c[4] coincident f11.c[3]
f2.c[4] coincident f3.c[2]
f2.c[0] coincident f3.c[1]
f2.c[3] coincident f10.c[4]
f2.c[4] coincident f10.c[3]
f2.c[2] coincident f11.c[3]
f2.c[3] coincident f11.c[2]
f3.c[4] coincident f4.c[2]
f3.c[0] coincident f4.c[1]
f3.c[3] coincident f9.c[4]
f3.c[4] coincident f9.c[3]
f3.c[2] coincident f10.c[3]
f3.c[3] coincident f10.c[2]
f4.c[4] coincident f5.c[2]
f4.c[0] coincident f5.c[1]
f4.c[3] coincident f8.c[4]
f4.c[4] coincident f8.c[3]
f4.c[2] coincident f9.c[3]
f4.c[3] coincident f9.c[2]
f5.c[3] coincident f6.c[2]
f5.c[4] coincident f6.c[1]
f5.c[2] coincident f8.c[3]
f5.c[3] coincident f8.c[2]
f6.c[2] coincident f8.c[2]
f6.c[3] coincident f8.c[1]
f6.c[4] coincident f11.c[0]
f6.c[0] coincident f11.c[4]
f8.c[4] coincident f9.c[2]
f8.c[0] coincident f9.c[1]
f9.c[4] coincident f10.c[2]
f9.c[0] coincident f10.c[1]
f10.c[4] coincident f11.c[2]
f10.c[0] coincident f11.c[1]
