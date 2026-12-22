unit mm
use std

// the block's faces against the corner lie in its frame's own three planes, which meet at the
// frame's origin
component Block() {
  in std.top {
    corner := point
    fix((0, 0)) corner
  }
}
block := Block()

// each mate: the two faces look the same way, and lie in one plane
block.std.z parallel(sense: same) std.z
block.std.origin coincident std.top
block.std.y parallel(sense: same) std.y
block.std.origin coincident std.front
block.std.x parallel(sense: same) std.x
block.std.origin coincident std.side
