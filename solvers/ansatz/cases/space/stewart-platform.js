export default function (s) {
  const [a, b, c] = ["A", "B", "C"].map((name) => s.fixed(name)), [p, q, r] = ["P", "Q", "R"].map((name) => s.point(name));
  for (const [from, to] of [[p, q], [q, r], [r, p]]) s.apart(from, to, 6 * Math.sqrt(3));
  for (const [foot, joint, leg] of [[a, p, "l1"], [b, p, "l2"], [b, q, "l3"], [c, q, "l4"], [c, r, "l5"], [a, r, "l6"]]) {
    s.give(s.apart(foot, joint, 0), (n) => n[leg]);
  }
}
