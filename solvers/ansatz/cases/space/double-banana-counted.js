export default function (s) {
  const [h, k, a, b, c, d, e, f] = ["H", "K", "A", "B", "C", "D", "E", "F"].map((name) => s.point(name));
  for (const [p, q, length] of [[a, b, 8], [b, c, Math.sqrt(52)], [c, a, Math.sqrt(52)], [d, e, 6], [e, f, Math.sqrt(34)],
    [f, d, Math.sqrt(34)]]) s.apart(p, q, length);
  for (const end of [h, k]) {
    for (const [p, length] of [[a, 13], [b, 13], [c, 15], [d, 13], [e, 13], [f, 15]]) s.apart(end, p, length);
  }
  s.count();
}
