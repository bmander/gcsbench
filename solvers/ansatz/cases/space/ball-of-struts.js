export default function (s) {
  const over = [[0, 2], [0, 4], [0, 6], [0, 8], [0, 9], [1, 3], [1, 4], [1, 6], [1, 10], [1, 11], [2, 5], [2, 7], [2, 8],
    [2, 9], [3, 5], [3, 7], [3, 10], [3, 11], [4, 6], [4, 8], [4, 10], [5, 7], [5, 8], [5, 10], [6, 9], [6, 11], [7, 9],
    [7, 11], [8, 10], [9, 11]];
  const p = Array.from({ length: 42 }, (_, i) => [12, 15, 24].includes(i) ? s.fixed(`P${i}`) : s.point(`P${i}`));
  const golden = (1 + Math.sqrt(5)) / 2;
  const isEdge = (a, b) => over.some(([c, d]) => c === Math.min(a, b) && d === Math.max(a, b));
  over.forEach((edge, i) => {
    for (const corner of edge) s.apart(p[corner], p[12 + i], 50 * Math.sqrt(2 - Math.sqrt(2 + 2 / Math.sqrt(5))));
    over.slice(i + 1).forEach((other, k) => {
      // two edges of one face: they share a corner, and there is an edge between the other two
      const shared = edge.find((c) => other.includes(c));
      if (shared === undefined) return;
      const [a, b] = [edge, other].map((pair) => pair.find((c) => c !== shared));
      if (isEdge(a, b)) s.apart(p[12 + i], p[12 + i + 1 + k], 50 / golden);
    });
  });
}
