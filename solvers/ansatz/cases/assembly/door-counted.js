import { GROUND, Z } from "../../assembly.js";

export default function (s) {
  const door = s.part("door");
  for (const height of [3, 17]) s.hinge(GROUND, [0, 0, height], Z, door, [0, 0, height], Z);
  s.count();
}
