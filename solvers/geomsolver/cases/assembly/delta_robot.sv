// Each part is an instance standing in a frame of its own; a rod is the distance it keeps.
unit mm
use std

// in radians
t1 := 0.3
t2 := 0.3
t3 := 0.3

component Arm() {
  in std.top {
    left := point
    right := point
    fix((8, 2)) left
    fix((8, -2)) right
  }
}
component Platform() {
  in std.top {
    left1 := point
    right1 := point
    left2 := point
    right2 := point
    left3 := point
    right3 := point
    fix((4, 2)) left1
    fix((4, -2)) right1
    fix((-2 - sqrt(3), 2 * sqrt(3) - 1)) left2
    fix((-2 + sqrt(3), 2 * sqrt(3) + 1)) right2
    fix((-2 + sqrt(3), -2 * sqrt(3) - 1)) left3
    fix((-2 - sqrt(3), -2 * sqrt(3) + 1)) right3
  }
}
arm1 := Arm()
arm2 := Arm()
arm3 := Arm()
platform := Platform()

// the three shafts, each with the way outward from it
in std.top {
  o := point
  fix((0, 0)) o
  repeat 3 as i {
    foot := point
    fix((10 * cos(i * 120deg), 10 * sin(i * 120deg))) foot
    out := line(o, foot)
    along := point
    fix((10 * cos(i * 120deg) - 10 * sin(i * 120deg), 10 * sin(i * 120deg) + 10 * cos(i * 120deg))) along
    shaft := line(foot, along)
  }
}

// the arms on their shafts, driven
arm1.std.origin coincident foot[0]
arm1.std.y parallel(sense: same) shaft[0]
out[0] angle(t1 * 180deg / pi, about: arm1.std.y) arm1.std.x
arm2.std.origin coincident foot[1]
arm2.std.y parallel(sense: same) shaft[1]
out[1] angle(t2 * 180deg / pi, about: arm2.std.y) arm2.std.x
arm3.std.origin coincident foot[2]
arm3.std.y parallel(sense: same) shaft[2]
out[2] angle(t3 * 180deg / pi, about: arm3.std.y) arm3.std.x
// the rods
arm1.left distance(20) platform.left1
arm1.right distance(20) platform.right1
arm2.left distance(20) platform.left2
arm2.right distance(20) platform.right2
arm3.left distance(20) platform.left3
arm3.right distance(20) platform.right3
// where it stands: reading its origin gives the platform a frame of its own, free of the world's
middle := point
middle coincident platform.std.origin
