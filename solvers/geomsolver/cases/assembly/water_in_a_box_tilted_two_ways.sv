// The box is an instance standing in a frame of its own, and the water what of it is under a level.
unit mm
use std
use std.solids
use std.sets
use std.measures (volume)

a := 0.2617993877991494
b := 0.17453292519943295
v := 2167.7
param h: Length hint(8)

component Box() {
  in std.top {
    o := point
    p := point
    q := point
    r := point
    fix((0, 0)) o
    fix((60, 0)) p
    fix((60, 40)) q
    fix((0, 40)) r
  }
  body := solid(std.solids.Prism(face(o, p, q, r, -> close), from: 0mm, to: 50mm))
}
box := Box()
box.std.origin coincident std.origin
// x rises through b about the world's y, and then the box turns through a about its own x
half := plane(u: hint(dir: (1, 0, 0)), v: hint(dir: (0, 1, 0))) hint(origin: (0, 0, 0))
half.origin coincident std.origin
half.v parallel(sense: same) std.y
std.x angle(-b * 180deg / pi, about: std.y) half.u
box.std.x parallel(sense: same) half.u
half.v angle(a * 180deg / pi, about: half.u) box.std.y
under := std.sets.HalfSpace(std.origin, std.z, d: h)
water := solid({ p | p in box.body; p in under })
volume(v * 1mm^3) water
