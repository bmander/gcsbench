import { GROUND, O, X, Y } from "../../assembly.js";

export default function (s) {
  const platform = s.part("platform");
  for (const i of [0, 1, 2]) {
    const [cos, sin] = [Math.cos((i * 2 * Math.PI) / 3), Math.sin((i * 2 * Math.PI) / 3)];
    const arm = s.part(`arm${i + 1}`);
    const motor = s.hinge(GROUND, [10 * cos, 10 * sin, 0], [-sin, cos, 0], arm, O, Y, [cos, sin, 0], X);
    s.drive(motor, (n) => n[`t${i + 1}`]);
    for (const side of [2, -2]) {
      s.distance(arm, [8, side, 0], platform, [4 * cos - side * sin, 4 * sin + side * cos, 0], 20);
    }
  }
}
