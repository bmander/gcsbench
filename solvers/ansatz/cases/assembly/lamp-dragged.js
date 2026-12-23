import { GROUND, O, Y } from "../../assembly.js";

export default function (s) {
  const [arm, stay, elbow, boom, link, head] = ["arm", "stay", "elbow", "boom", "link", "head"].map((name) => s.part(name));
  const end = [20, 0, 0];
  for (const [a, on_a, b, on_b] of [[GROUND, O, arm, O], [GROUND, [-4, 0, 0], stay, O], [arm, end, elbow, O],
    [stay, end, elbow, [-4, 0, 0]], [elbow, O, boom, O], [elbow, [0, 0, 4], link, O], [boom, end, head, O],
    [link, end, head, [0, 0, 4]]]) {
    s.hinge(a, on_a, Y, b, on_b, Y);
  }
  s.pointer(head, [6, 0, -2]);
}
