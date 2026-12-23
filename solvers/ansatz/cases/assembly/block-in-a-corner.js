import { GROUND, O, X, Y, Z } from "../../assembly.js";

export default function (s) {
  const block = s.part("block");
  for (const way of [X, Y, Z]) s.flush(GROUND, O, way, block, O, way.map((v) => -v));
}
