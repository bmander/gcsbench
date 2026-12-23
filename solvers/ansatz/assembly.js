// What the cases share: an Ansatz model, its parts by name, and what of it is asked for.
import { MotionSession, solve } from "ansatz-wasm";

export const GROUND = 1;
export const O = [0, 0, 0], X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1];

const vec = ([x, y, z]) => ({ x, y, z });
const axis = (origin, direction) => ({ origin: vec(origin), direction: vec(direction) });

export class Assembly {
  entities = [];
  constraints = [];
  named = [];      // [name, entity, whether it is only a point]
  driven = [];     // joints the frames drive: { joint, coordinate, law }
  given = [];      // constraints the frames give a value: { kind, law }
  counted = false;

  constructor(start) {
    this.start = start;
    this.body(O);
    this.say({ type: "fixed", a: GROUND });
  }

  /** A part the case names. */
  part(name) {
    const [x, y, z, w, i, j, k] = this.start[name];
    const id = this.body([x, y, z], turned([w, i, j, k]));
    this.named.push([name, id, false]);
    return id;
  }

  /** A part the case has no name for. */
  body(at, vector = O) {
    const id = this.entities.length + 1;
    this.entities.push({ id, geometry: { type: "rigid3", pose: { translation: vec(at), rotation: { vector } } } });
    return id;
  }

  /** A point the case names: a part of which only the origin counts. */
  point(name) {
    const id = this.body(this.start[name]);
    this.named.push([name, id, true]);
    return id;
  }

  /** One it names, held where it starts. */
  fixed(name) {
    const id = this.point(name);
    this.say({ type: "fixed", a: id });
    return id;
  }

  say(kind) {
    const id = this.constraints.length + 1;
    this.constraints.push({ id, kind });
    return id;
  }

  /** How far a place of one part is from a place of another. */
  distance(a, on_a, b, on_b, value) {
    return this.say({ type: "distance", a, b, a_anchor: vec(on_a), b_anchor: vec(on_b), value });
  }

  /** How far one point is from another. */
  apart(a, b, value) {
    return this.distance(a, O, b, O, value);
  }

  angle(a, way_a, b, way_b, value) {
    return this.say({ type: "angle", a, b, a_dir: vec(way_a), b_dir: vec(way_b), value });
  }

  /** A hinge about an axis of each, a place of it and its direction; its angle runs from `ref_a` to `ref_b`. */
  hinge(a, on_a, way_a, b, on_b, way_b, ref_a, ref_b) {
    const refs = ref_a ? { a_ref: vec(ref_a), b_ref: vec(ref_b) } : {};
    return this.say({ type: "revolute", a, b, a_axis: axis(on_a, way_a), b_axis: axis(on_b, way_b), ...refs });
  }

  /** A slide along an axis of each, where `ref_a` and `ref_b` are the same way. */
  slide(a, on_a, way_a, b, on_b, way_b, ref_a, ref_b) {
    return this.say({ type: "prismatic", a, b, a_axis: axis(on_a, way_a), b_axis: axis(on_b, way_b),
      a_ref: vec(ref_a), b_ref: vec(ref_b), roll: 0 });
  }

  /** A face of one flat on a face of the other, each by a place in it and its outward normal. */
  flush(a, on_a, out_a, b, on_b, out_b) {
    return this.say({ type: "mate", a, b, a_plane: { origin: vec(on_a), normal: vec(out_a) },
      b_plane: { origin: vec(on_b), normal: vec(out_b) } });
  }

  /** A pin of one, along its y axis, in a shoe that slides along the x axis of the other: a pin in a slot. */
  shoe(track, on_track, part, pin) {
    const shoe = this.body([20, 0, 0]);
    this.slide(track, on_track, X, shoe, O, X, Y, Y);
    this.hinge(shoe, O, Y, part, pin, Y);
  }

  axis(origin, direction) {
    return axis(origin, direction);
  }

  /** A part that slides along a line of the other and turns about it. */
  sleeve(a, on_a, way_a, b, on_b, way_b) {
    return this.say({ type: "cylindrical", a, b, a_axis: axis(on_a, way_a), b_axis: axis(on_b, way_b) });
  }

  /** The direction from one point the case names to another, as they start. */
  way(from, to) {
    return this.start[to].map((v, i) => v - this.start[from][i]);
  }

  /** A part put at a point the case names, its x axis along the way from there to another, or from `from` to `to`. */
  between(at, to, from = at) {
    const way = this.way(from, to), length = Math.hypot(...way);
    // turned from the x axis about what is square to both
    const [, y, z] = way, sine = Math.hypot(y, z), angle = Math.atan2(sine, way[0]);
    return this.body(this.start[at], sine < 1e-12 * length ? O : [0, -z / sine * angle, y / sine * angle]);
  }

  /** A point kept on the line through two that are held. Gives the point. */
  along(from, to, point) {
    this.sleeve(GROUND, this.start[from], this.way(from, to), point, O, X);
    return point;
  }

  ball(a, on_a, b, on_b) {
    return this.say({ type: "spherical", a, b, a_point: vec(on_a), b_point: vec(on_b) });
  }

  /** The frames drive a joint; one that moves two ways by the `coordinate` named. */
  drive(joint, law, coordinate) {
    this.driven.push({ joint, coordinate, law });
  }

  /** The frames give a constraint its value. */
  give(index, law) {
    this.given.push({ kind: this.constraints[index - 1].kind, law: (n) => ({ value: law(n) }) });
  }

  /** A pointer pulls a place of a part: the place is held to (px, py, pz). */
  pointer(part, place) {
    const index = this.distance(GROUND, O, part, place, 0);
    this.given.push({ kind: this.constraints[index - 1].kind, law: (n) => ({ a_anchor: vec([n.px, n.py, n.pz]) }) });
  }

  /** The case asks what is free, said twice or in conflict. */
  count() {
    this.counted = true;
  }

  model() {
    return { entities: this.entities, constraints: this.constraints };
  }

  answer(numbers) {
    if (!this.motion) {
      for (const { kind, law } of this.given) Object.assign(kind, law(numbers));
      const said = solve(this.model());
      if (!said.ok) return { status: "error", reason: said.error.message };
      const { outcome, entities, diagnostics } = said.result;
      if (this.counted) {
        // a point has three ways to move: as a part that only its origin counts of, it turns as well
        const turns = 3 * this.named.filter(([, , point]) => point).length;
        return { status: "ok", freedoms: diagnostics.dof_remaining - turns,
          redundant: diagnostics.redundant_constraints.length > 0, conflict: outcome === "inconsistent" };
      }
      if (outcome !== "converged") return { status: "unsolved", reason: outcome };
      this.entities = entities;
      if (this.driven.length) this.motion = new MotionSession({ model: this.model() });
    }
    // a motion drives one joint at a time
    for (const { joint, coordinate, law } of this.driven) {
      const said = coordinate ? this.motion.driveCoordinate(joint, coordinate, law(numbers))
        : this.motion.drive(joint, law(numbers));
      if (!said.ok) return { status: "unsolved", reason: said.error.message };
      this.entities = said.result.report.entities;
      if (!said.result.reached) return { status: "unsolved", reason: said.result.stopped };
    }
    const at = {};
    for (const [name, id, point] of this.named) {
      const { translation: { x, y, z }, rotation: { vector } } = this.entities.find((e) => e.id === id).geometry.pose;
      at[name] = point ? [x, y, z] : [x, y, z, ...quaternion(vector)];
    }
    return { status: "ok", at };
  }
}

/** A quaternion, its real part first, as the axis it turns about times the angle, and back. */
function turned([w, x, y, z]) {
  const sine = Math.hypot(x, y, z);
  if (sine === 0) return [0, 0, 0];
  const angle = 2 * Math.atan2(w < 0 ? -sine : sine, Math.abs(w));
  return [x, y, z].map((v) => (v / sine) * angle);
}

function quaternion(vector) {
  const angle = Math.hypot(...vector);
  if (angle === 0) return [1, 0, 0, 0];
  return [Math.cos(angle / 2), ...vector.map((v) => (v / angle) * Math.sin(angle / 2))];
}
