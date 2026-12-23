import { GROUND, O, X, Y, Z } from "../../assembly.js";

export default function (s) {
  const drive = s.part("drive");
  s.drive(s.hinge(GROUND, O, Z, drive, O, Z, X, X), (n) => n.t);
  let first;
  for (let i = 0; i < 6; i++) {
    const blade = s.part(`b${i + 1}`);
    const [cos, sin] = [Math.cos((i * Math.PI) / 3), Math.sin((i * Math.PI) / 3)];
    // each pivot's angle is counted from a sixth of a turn on, so the pattern is one angle for all
    const pivot = s.hinge(GROUND, [50 * cos, 50 * sin, 0], Z, blade, O, Z, [cos, sin, 0], [-1, 0, 0]);
    if (i === 0) {
      // the first pin turns in a shoe that slides in the slot
      const shoe = s.body([20, 0, 0]);
      s.slide(drive, O, X, shoe, O, X, Y, Y);
      s.hinge(shoe, O, Z, blade, [30, 0, 0], Z);
      first = pivot;
    } else {
      s.say({ type: "transmission", joint_a: first, joint_b: pivot, ratio: 1 });
    }
  }
}
