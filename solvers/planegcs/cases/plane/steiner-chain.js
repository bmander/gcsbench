import { line, param } from "../../sketch.js";
import { ring, measures } from "../../steiner.js";

export { measures };
export const sketch = (start) => [
  param("t", 0),
  ...ring(start),
  line("O", "Q"),
  line("O", "C1"),
  { id: "drive", type: "l2l_angle_ll", l1_id: "OQ", l2_id: "OC1", angle: "t" },
];

export const frame = (gcs, { t }) => gcs.set_sketch_param("t", t);
