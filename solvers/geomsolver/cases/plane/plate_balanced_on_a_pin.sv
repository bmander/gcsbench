unit mm
use std
use std.solids

in std.front {
  H := point hint((80, 20))
  coin := circle(center: H) hint(r: 6)
  std.origin distance(20, along: up) H
  pin := point
  fix((49, 30.5)) pin
}
drill := solid(std.solids.Prism(face(coin), from: 0mm, to: 1mm))
// what is drilled away, and the whole plate less it, balance about the pin: the hole, `reach` past it,
// weighs less than the whole, whose middle is 1 short of it, by as many times
param reach: Length hint(31mm)
integral(1 over p in drill) * reach == 100mm * 60mm * 1mm * (50mm - 49mm)
in std.front {
  pin distance(reach, along: right) H
  pin distance((30 - 30.5) / (50 - 49) * reach, along: up) H
}
