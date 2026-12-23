export default function (s) {
  const a = [0, 1, 2].map((i) => s.fixed(`A${i}`)), b = [0, 1, 2].map((i) => s.point(`B${i}`));
  for (const i of [0, 1, 2]) {
    s.apart(b[i], b[(i + 1) % 3], 30 * Math.sqrt(3));
    s.apart(a[i], b[(i + 2) % 3], 50);
    s.apart(a[i], b[i], Math.sqrt(2500 + 1800 * Math.sqrt(3)));
  }
}
