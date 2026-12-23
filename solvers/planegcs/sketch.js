// Shorthand for the primitives the cases share: each returns the plain object PlaneGCS takes.
export const fixed = (id, [x, y]) => ({ id, type: "point", x, y, fixed: true });
export const point = (id, [x, y]) => ({ id, type: "point", x, y, fixed: false });
export const line = (p1_id, p2_id) => ({ id: p1_id + p2_id, type: "line", p1_id, p2_id });
/** `distance` is a number, or the name of a sketch parameter. */
export const distance = (p1_id, p2_id, distance) =>
  ({ id: `|${p1_id}${p2_id}|`, type: "p2p_distance", p1_id, p2_id, distance });
export const param = (name, value) => ({ type: "param", name, value });

/** An arc about `center`, anticlockwise from one line's end to the next one's start, meeting both without
 * a kink. It starts where `at` puts those points. */
export const arc = (at, center, start, end, radius, before, after) => {
  const id = `${center}arc`, [cx, cy] = at[center];
  const toward = (p) => Math.atan2(at[p][1] - cy, at[p][0] - cx);
  return [
    { id, type: "arc", c_id: center, start_id: start, end_id: end, radius: Math.hypot(at[start][0] - cx, at[start][1] - cy),
      start_angle: toward(start), end_angle: toward(end) },
    { id: `${id} rules`, type: "arc_rules", a_id: id },
    { id: `${id} radius`, type: "arc_radius", a_id: id, radius },
    { id: `${id} in`, type: "angle_via_point", crv1_id: before, crv2_id: id, p_id: start, angle: 0 },
    { id: `${id} out`, type: "angle_via_point", crv1_id: after, crv2_id: id, p_id: end, angle: 0 },
  ];
};

/** What PlaneGCS finds in a sketch, without the solution. */
export const diagnosis = (gcs) => ({
  freedoms: gcs.gcs.dof(),
  redundant: gcs.has_gcs_redundant_constraints(),
  conflict: gcs.has_gcs_conflicting_constraints(),
});
