import { GROUND, O, X, Y, Z } from "../../assembly.js";

export default function (s) {
  const turn = ring(s);
  s.drive(turn, (n) => n.t);
}

/** Four hinges in a ring. Gives the crank's on the ground. */
export function ring(s) {
  const [crank, coupler, follower] = ["crank", "coupler", "follower"].map((name) => s.part(name));
  const leaning = [0, -1 / 2, Math.sqrt(3) / 2];
  const turn = s.hinge(GROUND, O, Z, crank, O, Z, X, X);
  s.hinge(crank, [10, 0, 0], leaning, coupler, O, Z);
  s.hinge(coupler, [20, 0, 0], [0, -1, 0], follower, O, Z);
  s.hinge(follower, [10, 0, 0], leaning, GROUND, [-20, 0, 0], Y);
  return turn;
}
