// Each link hangs along the pull in it.  The pulls are drawn beside the chain: the same way across at every link,
// and up a link's weight more at each, so link k runs along the line from `pole` to `pull[k]`.
unit mm
use std

in std.front {
  repeat 21 as i { P := point hint((6.55 * i, 1.39 * i)) }
  fix((0, 0)) P[0]
  fix((131.08120705430736, 27.820816629939536)) P[20]
  pole := point hint((200, 0))
  repeat 20 as k {
    pull := point hint((240, 10 * k - 80))
    fix(x == 240, y == 10 * k) pull
    link := line(P[k], P[k + 1])
    length(10) link
    link parallel(sense: same) (line(pole, pull))
  }
}
