import { fixed, point, line, distance } from "../../sketch.js";

// Each link hangs along the pull in it. The pulls are drawn beside the chain, from one point to places a link's weight
// apart up a line: the pull has the same way across at every link, and one weight more up with each.
export const sketch = (start) => {
  const links = Array.from({ length: 20 }, (_, k) => k);
  return [
    ...Object.keys(start).map((p) => (p === "P0" || p === "P20" ? fixed : point)(p, start[p])),
    point("pole", [-10, -80]),
    ...links.flatMap((k) => {
      const [a, b] = [`P${k}`, `P${k + 1}`];
      return [
        distance(a, b, 10),
        fixed(`up${k}`, [0, -100 + 10 * k]),
        line(a, b),
        line("pole", `up${k}`),
        { id: `hang ${k}`, type: "parallel", l1_id: a + b, l2_id: `poleup${k}` },
      ];
    }),
  ];
};
