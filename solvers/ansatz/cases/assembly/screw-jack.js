import { GROUND, O, X, Y, Z } from "../../assembly.js";

export default function (s) {
  const [screw, right, left, head] = ["screw", "right", "left", "head"].map((name) => s.part(name));
  s.slide(GROUND, O, Z, head, O, Z, X, X);
  for (const [nut, start, lead] of [[right, 52, 10], [left, -52, -10]]) {
    // it goes up and down on a carriage that goes to and fro, and so never turns
    const carriage = s.body([start, 0, 0]);
    s.slide(GROUND, O, X, carriage, O, X, Y, Y);
    s.slide(carriage, O, Z, nut, O, Z, X, X);
    const thread = s.say({ type: "helical", a: nut, b: screw, a_axis: s.axis(O, X), b_axis: s.axis([start, 0, 0], X),
      a_ref: { x: 0, y: 1, z: 0 }, b_ref: { x: 0, y: 1, z: 0 }, lead });
    if (nut === right) s.drive(thread, (n) => n.t, "rotation");
    for (const end of [GROUND, head]) s.distance(end, O, nut, O, 60);
  }
}
