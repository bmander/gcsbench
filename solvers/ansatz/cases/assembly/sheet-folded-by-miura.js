import { GROUND, O, X, Y } from "../../assembly.js";

export default function (s) {
  const facets = Array.from({ length: 36 }, (_, k) => s.part(`f${k}`));
  facets.forEach((facet, k) => {
    const lean = k % 2 ? -1 / 2 : 1 / 2, back = Math.sqrt(3) / 2;
    // the edge that goes back from the right corner of the one is that from the left corner of the next
    if (k % 6 < 5) s.hinge(facet, [20, 0, 0], [lean, back, 0], facets[k + 1], O, [-lean, back, 0]);
    if (k < 30) s.hinge(facet, [20 * lean, 20 * back, 0], X, facets[k + 6], O, X);
  });
  s.ball(GROUND, O, facets[0], O);
  const corner = s.body([s.start.f5[0], 0, 0]);
  s.drive(s.slide(GROUND, O, X, corner, O, X, Y, Y), (n) => n.w);
  s.ball(corner, O, facets[5], [20, 0, 0]);
  // a corner that stays level rides on one carriage that goes across another
  const [x, y] = s.start.f24;
  const across = s.body([x, 0, 0]), over = s.body([x, y, 0]);
  s.slide(GROUND, O, X, across, O, X, Y, Y);
  s.slide(across, O, Y, over, O, Y, X, X);
  s.ball(over, O, facets[24], O);
}
