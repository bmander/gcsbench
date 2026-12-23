import { fixed, point, line, param, distance, circle, touch } from "../../sketch.js";

// The outline in one curve, since a contact holds on one: arcs and flanks as quadratics, end to end, clockwise from
// the back of the base. Each pole turns with the cam, at its own distance from the origin and angle from the nose.
const lean = Math.acos((30 - 8) / 45), h = (Math.PI - lean) / 4;
const polar = (r, a) => [r * Math.cos(a), r * Math.sin(a)];
const beside = ([x, y]) => [x + 45, y];
const middle = ([a, b], [c, d]) => [(a + c) / 2, (b + d) / 2];
/** The poles of an arc of radius `r` from the angle `a`, `2 * h` clockwise, the first left out. */
const arc = (r, a, h) => [[polar(r / Math.cos(h), a - h), Math.cos(h)], [polar(r, a - 2 * h), 1]];
const flank = (from, to) => [[middle(from, to), 1], [to, 1]];
const moved = (poles) => poles.map(([p, w]) => [beside(p), w]);
const POLES = [
  [polar(30, Math.PI), 1],
  ...arc(30, Math.PI, h),
  ...arc(30, Math.PI - 2 * h, h),
  ...flank(polar(30, lean), beside(polar(8, lean))),
  ...moved(arc(8, lean, lean / 2)),
  ...moved(arc(8, 0, lean / 2)),
  ...flank(beside(polar(8, -lean)), polar(30, -lean)),
  ...arc(30, -lean, h),
  ...arc(30, -lean - 2 * h, h),
];
const KNOTS = [0, 1, 2, 3, 4, 5, 6, 7, 8];

/** A point that turns with the cam, whose nose starts straight below the origin. */
const turning = (id, [x, y]) => [
  point(id, [y, -x]),
  distance("O", id, Math.hypot(x, y)),
  { id: `${id} turns`, type: "p2p_angle_incr_angle", p1_id: "O", p2_id: id, angle: "t", incrAngle: Math.atan2(y, x) - Math.PI / 2 },
];

export const sketch = ({ F, N, T }) => [
  param("t", 0),
  fixed("O", [0, 0]),
  fixed("Y", [0, 90]),
  line("O", "Y"),
  ...turning("N", [45, 0]),
  ...POLES.flatMap(([at], i) => turning(`q${i}`, at)),
  { id: "cam", type: "bspline", pole_ids: POLES.map((_, i) => `q${i}`), weights: POLES.map(([, w]) => w), degree: 2,
    periodic: false, knots: KNOTS, mult: KNOTS.map((k) => (k % 8 ? 2 : 3)) },
  point("F", F),
  point("T", T),
  { id: "F on the axis", type: "point_on_line_pl", p_id: "F", l_id: "OY" },
  ...circle("roller", "F", 10),
  // clockwise round the cam and anticlockwise round the roller are one way where they touch
  ...touch("cam", "roller", "T", 0, 0),
];

export const frame = (gcs, { t }) => gcs.set_sketch_param("t", t);
