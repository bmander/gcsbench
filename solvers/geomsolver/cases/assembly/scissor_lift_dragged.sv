// Each part is an instance standing in a frame of its own, drawn in the plane its hinges cross;
// each hinge is what it holds.
unit mm
use std

component Bar() {
  in std.front {
    left := point
    right := point
    fix((-10, 0)) left
    fix((10, 0)) right
  }
}
component Platform() {
  in std.front {
    grip := point
    fix((10, 1)) grip
  }
}
up1 := Bar()
down1 := Bar()
up2 := Bar()
down2 := Bar()
up3 := Bar()
down3 := Bar()
up4 := Bar()
down4 := Bar()
platform := Platform()

// on the ground
up1.left coincident std.origin
down1.right coincident std.x
up1.std.y parallel(sense: same) std.y
// each pair hinged at its middle, and to the pair below
down1.std.origin coincident up1.std.origin
down1.std.y parallel(sense: same) up1.std.y
up2.left coincident down1.left
up2.std.y parallel(sense: same) down1.std.y
down2.right coincident up1.right
down2.std.origin coincident up2.std.origin
down2.std.y parallel(sense: same) up2.std.y
up3.left coincident down2.left
up3.std.y parallel(sense: same) down2.std.y
down3.right coincident up2.right
down3.std.origin coincident up3.std.origin
down3.std.y parallel(sense: same) up3.std.y
up4.left coincident down3.left
up4.std.y parallel(sense: same) down3.std.y
down4.right coincident up3.right
down4.std.origin coincident up4.std.origin
down4.std.y parallel(sense: same) up4.std.y
// the platform
platform.std.origin coincident down4.left
platform.std.y parallel(sense: same) down4.std.y
up4.right coincident platform.std.x
// what the pointer takes hold of: a point in space, where the platform is
grip := point
grip coincident platform.grip
