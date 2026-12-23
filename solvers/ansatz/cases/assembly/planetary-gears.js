import { GROUND, O, X, Z } from "../../assembly.js";

export default function (s) {
  const sun = s.part("sun"), carrier = s.part("carrier");
  s.drive(s.hinge(GROUND, O, Z, sun, O, Z, X, X), (n) => n.t);
  // seen from the carrier, every gear turns about a pin that stands
  const ofSun = s.hinge(carrier, O, Z, sun, O, Z, X, X);
  const ofRing = s.hinge(carrier, O, Z, GROUND, O, Z, X, X);
  for (const i of [0, 1, 2]) {
    const planet = s.part(`p${i + 1}`);
    const pin = [36 * Math.cos((i * 2 * Math.PI) / 3), 36 * Math.sin((i * 2 * Math.PI) / 3), 0];
    const own = s.hinge(carrier, pin, Z, planet, O, Z, X, X);
    s.say({ type: "transmission", joint_a: ofSun, joint_b: own, ratio: -20 / 16 });
    s.say({ type: "transmission", joint_a: ofRing, joint_b: own, ratio: 52 / 16 });
  }
}
