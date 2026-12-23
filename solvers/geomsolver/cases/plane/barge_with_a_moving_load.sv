unit mm
use std

c := 0

// the upright line through the center of the area a, b, c, d
component Upright(a: point, b: point, c: point, d: point, s: Scalar) {
  ab := a.x * b.y - b.x * a.y
  bc := b.x * c.y - c.x * b.y
  cd := c.x * d.y - d.x * c.y
  da := d.x * a.y - a.x * d.y
  p := point(x: ((a.x + b.x) * ab + (b.x + c.x) * bc + (c.x + d.x) * cd + (d.x + a.x) * da) / (3 * (ab + bc + cd + da)), y: 20mm * s)
}
param v: Length hint(20mm)
param span: Length hint(25mm)

in std.front {
  K := point hint((0, -20))
  D := point hint((0, 20))
  K coincident std.z
  mast := line(K, D)
  length(40) mast
  // the box, starboard on the right
  k1 := point hint((40, -20))
  k2 := point hint((-40, -20))
  d1 := point hint((40, 20))
  d2 := point hint((-40, 20))
  bottom := line(k2, k1)
  deck := line(D, d1)
  starboard := line(k1, d1)
  port := line(k2, d2)
  bottom perpendicular(sense: ccw) mast
  mast perpendicular(sense: cw) deck
  K coincident bottom
  K distance(40, along: deck) k1
  k2 distance(40, along: deck) K
  length(40) deck
  D distance(-40, along: deck) d2
  D distance(0, along: mast) d2
  // where the water meets it
  U := point hint((40, 0))
  V := point hint((-40, 0))
  U coincident std.x
  V coincident std.x
  U coincident starboard
  V coincident port
  k2 distance(v) V
  k1 distance(1600mm * 2 / 80 - v) U   // the area under water is 1600
  // what it carries, and its own weight
  load := point hint((0, 20))
  own := point hint((0, -5))
  D distance(c, along: deck) load
  D distance(0, along: mast) load
  own coincident mast
  K distance(15) own
  // the two together
  beam := line(own, load)
  own distance(span) load
  G := point hint((0, 0))
  G coincident beam
  own distance(0.2 * span) G
}
// what is under water has its center of area, and it is at rest, straight above or below G
over := trace(Upright(k2, k1, U, V).p over s in (-2, 2))
G coincident over
