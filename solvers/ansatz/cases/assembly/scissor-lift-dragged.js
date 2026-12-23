import { GROUND, O, Y } from "../../assembly.js";

export default function (s) {
  const bars = [1, 2, 3, 4].map((i) => [s.part(`up${i}`), s.part(`down${i}`)]);
  const platform = s.part("platform");
  const left = [-10, 0, 0], right = [10, 0, 0];
  s.hinge(GROUND, O, Y, bars[0][0], left, Y);
  s.shoe(GROUND, O, bars[0][1], right);
  bars.forEach(([up, down], i) => {
    s.hinge(up, O, Y, down, O, Y);
    if (i > 0) {
      s.hinge(bars[i - 1][1], left, Y, up, left, Y);
      s.hinge(bars[i - 1][0], right, Y, down, right, Y);
    }
  });
  s.hinge(bars[3][1], left, Y, platform, O, Y);
  s.shoe(platform, O, bars[3][0], right);
  s.pointer(platform, [10, 0, 1]);
}
