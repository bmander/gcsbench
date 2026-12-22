// Shorthand for the primitives the cases share: each returns the plain object PlaneGCS takes.
export const fixed = (id, [x, y]) => ({ id, type: "point", x, y, fixed: true });
export const point = (id, [x, y]) => ({ id, type: "point", x, y, fixed: false });
export const line = (p1_id, p2_id) => ({ id: p1_id + p2_id, type: "line", p1_id, p2_id });
/** `distance` is a number, or the name of a sketch parameter. */
export const distance = (p1_id, p2_id, distance) =>
  ({ id: `|${p1_id}${p2_id}|`, type: "p2p_distance", p1_id, p2_id, distance });
export const param = (name, value) => ({ type: "param", name, value });

/** What PlaneGCS finds in a sketch, without the solution. */
export const diagnosis = (gcs) => ({
  freedoms: gcs.gcs.dof(),
  redundant: gcs.has_gcs_redundant_constraints(),
  conflict: gcs.has_gcs_conflicting_constraints(),
});
