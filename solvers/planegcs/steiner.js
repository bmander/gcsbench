import { fixed, point } from "./sketch.js";

export const RING = [1, 2, 3, 4, 5, 6];

/** The six circles and their eighteen tangencies. */
export const ring = (start) => [
  fixed("O", start.O),
  fixed("Q", start.Q),
  ...RING.flatMap((n) => [
    point(`C${n}`, start[`C${n}`]),
    { id: `c${n}`, type: "circle", c_id: `C${n}`, radius: start[`r${n}`][0] },
  ]),
  ...RING.flatMap((n) => {
    const next = (n % 6) + 1;
    const rd1 = { o_id: `c${n}`, prop: "radius" };
    return [
      { id: `inner ${n}`, type: "tangent_circumf", p1_id: `C${n}`, p2_id: "O", rd1, rd2: 10, internal: false },
      { id: `outer ${n}`, type: "tangent_circumf", p1_id: `C${n}`, p2_id: "Q", rd1, rd2: 36, internal: true },
      { id: `next ${n}`, type: "tangent_circumf", p1_id: `C${n}`, p2_id: `C${next}`, rd1,
        rd2: { o_id: `c${next}`, prop: "radius" }, internal: false },
    ];
  }),
];

export const measures = Object.fromEntries(
  RING.map((n) => [`r${n}`, (gcs) => gcs.sketch_index.get_primitive(`c${n}`).radius]));
