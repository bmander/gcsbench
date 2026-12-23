// a face, the edge of it that another hangs from, and that one, by its edge 0
const HINGES = [[0, 0, 1], [0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5], [1, 2, 6],
  [6, 3, 7], [7, 1, 8], [7, 2, 9], [7, 3, 10], [7, 4, 11]];
// the other edges that meet when it is closed: a face and an edge of it, and the same again
const MEET = [[1, 4, 2, 1], [1, 1, 5, 4], [1, 3, 11, 3], [2, 4, 3, 1], [2, 3, 10, 3], [2, 2, 11, 2], [3, 4, 4, 1],
  [3, 3, 9, 3], [3, 2, 10, 2], [4, 4, 5, 1], [4, 3, 8, 3], [4, 2, 9, 2], [5, 3, 6, 1], [5, 2, 8, 2],
  [6, 2, 8, 1], [6, 4, 11, 4], [8, 4, 9, 1], [9, 4, 10, 1], [10, 4, 11, 1]];

const middle = (k) => [Math.cos(0.4 * Math.PI * k), Math.sin(0.4 * Math.PI * k), 0].map((v) => (v * 10) / Math.tan(0.2 * Math.PI));
const along = (k, way = 1) => [-Math.sin(0.4 * Math.PI * k) * way, Math.cos(0.4 * Math.PI * k) * way, 0];
const corner = (k) => middle(k).map((v, i) => v - 10 * along(k)[i]);

export default function (s) {
  const face = Array.from({ length: 12 }, (_, k) => s.part(`f${k}`));
  s.say({ type: "fixed", a: face[0] });
  for (const [a, k, b] of HINGES) s.hinge(face[a], middle(k), along(k), face[b], middle(0), along(0, -1));
  for (const [a, i, b, j] of MEET) {
    s.ball(face[a], corner(i), face[b], corner(j + 1));
    s.ball(face[a], corner(i + 1), face[b], corner(j));
  }
}
