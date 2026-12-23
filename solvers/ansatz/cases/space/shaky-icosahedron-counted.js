export default function (s) {
  const names = [..."ABCDEFGHIJKL"], p = names.map((name) => s.point(name));
  names.forEach((from, i) => names.slice(i + 1).forEach((to, k) => {
    // the edges are the pairs that stand 40 or ten roots of six apart
    const j = i + 1 + k, square = s.start[from].reduce((sum, v, axis) => sum + (v - s.start[to][axis]) ** 2, 0);
    if (square === 600 || (square === 1600 && Math.floor(i / 4) === Math.floor(j / 4))) s.apart(p[i], p[j], Math.sqrt(square));
  }));
  s.count();
}
