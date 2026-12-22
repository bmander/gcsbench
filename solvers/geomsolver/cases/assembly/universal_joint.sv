// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

param t: Angle over (0deg, 360deg)

component Yoke() {
  in std.top {
    tip := point
    fix((0, 6)) tip
  }
}
component Spider() {
  in std.top {
    tip := point
    fix((6, 0)) tip
  }
}
input := Yoke()
spider := Spider()
output := Yoke()

// the output's shaft, at 35 degrees to the input's
in std.top {
  o := point
  fix((0, 0)) o
  away := point hint((8, 5))
  shaft := line(o, away)
  length(10) shaft
  datum := line(o, hint((10, 0)))
  length(10) datum
  horizontal datum
  datum angle(35deg) shaft
}

// the input in its bearing, driven
input.std.origin coincident std.origin
input.std.x parallel(sense: same) std.x
std.y angle(t, about: std.x) input.std.y
// the spider's arms in the two yokes
spider.std.origin coincident input.std.origin
spider.std.x parallel(sense: same) input.std.y
output.std.origin coincident spider.std.origin
output.std.y parallel(sense: same) spider.std.y
// the output in its bearing
output.std.origin coincident std.origin
output.std.x parallel(sense: same) shaft
