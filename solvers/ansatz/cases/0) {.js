import { O, X, Y, Z } from "../../assembly.js";

export default function (s) {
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
