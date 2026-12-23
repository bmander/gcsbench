// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

param t: Angle over (0deg, 720deg)
// the carrier's angle is the solve's, and the ring and the sun give the planets' by it
param c: Angle hint(0)
planet := -36 / 16 * c

component Wheel() {
  in std.top {
    o := point
    fix((0, 0)) o
  }
}
component Carrier() {
  in std.top {
    o := point
    fix((0, 0)) o
    pin1 := point
    pin2 := point
    pin3 := point
    fix((36, 0)) pin1
    fix((-18, 18 * sqrt(3))) pin2
    fix((-18, -18 * sqrt(3))) pin3
  }
}
sun := Wheel()
carrier := Carrier()
p1 := Wheel()
p2 := Wheel()
p3 := Wheel()

sun.std.origin coincident std.origin
sun.std.z parallel(sense: same) std.z
std.x angle(t, about: std.z) sun.std.x
carrier.std.origin coincident std.origin
carrier.std.z parallel(sense: same) std.z
std.x angle(c, about: std.z) carrier.std.x
p1.std.origin coincident carrier.pin1
p2.std.origin coincident carrier.pin2
p3.std.origin coincident carrier.pin3
p1.std.z parallel(sense: same) carrier.std.z
p2.std.z parallel(sense: same) carrier.std.z
p3.std.z parallel(sense: same) carrier.std.z
std.x angle(planet, about: std.z) p1.std.x
std.x angle(planet, about: std.z) p2.std.x
std.x angle(planet, about: std.z) p3.std.x
// the sun rolls on the first planet
std.x angle((36 * c - 16 * planet) / 20, about: std.z) sun.std.x
