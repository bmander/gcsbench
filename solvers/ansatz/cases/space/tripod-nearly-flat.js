export default function (s) {
  const p = s.point("P");
  for (const [foot, leg] of [["A", "l1"], ["B", "l2"], ["C", "l3"]]) s.give(s.apart(s.fixed(foot), p, 0), (n) => n[leg]);
}
