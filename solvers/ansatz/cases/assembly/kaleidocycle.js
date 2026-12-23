import { O, X, Z } from "../../assembly.js";

export default function (s) {
  const turn = ring(s);
  s.drive(turn, (n) => n.t);
}

/** Six links, the first held. Gives the hinge between it and the second. */
export function ring(s) {
  const links = [1, 2, 3, 4, 5, 6].map((i) => s.part(`link${i}`));
  s.say({ type: "fixed", a: links[0] });
  return links.map((link, i) => s.hinge(link, [10, 0, 0], [0, i % 2 ? 1 : -1, 0], links[(i + 1) % 6], O, Z, X, X))[0];
}
