import { GROUND, O, X, Y, Z } from "../../assembly.js";

export default function (s) {
  const [shaft, crown, left, right, spider] = ["shaft", "crown", "left", "right", "spider"].map((name) => s.part(name));
  const ofShaft = s.hinge(GROUND, O, Y, shaft, O, Y, Z, Z);
  const ofCrown = s.hinge(GROUND, O, X, crown, O, X, Y, Y);
  const ofRight = s.hinge(GROUND, O, X, right, O, X, Y, Y);
  // seen from the crown, both half axles and the spider turn about axes that stand
  const fromLeft = s.hinge(crown, O, X, left, O, X, Y, Y);
  const fromRight = s.hinge(crown, O, X, right, O, X, Y, Y);
  const ofSpider = s.hinge(crown, O, Z, spider, O, Z, X, X);
  s.say({ type: "transmission", joint_a: ofShaft, joint_b: ofCrown, ratio: 11 / 41 });
  s.say({ type: "transmission", joint_a: fromLeft, joint_b: ofSpider, ratio: 16 / 10 });
  s.say({ type: "transmission", joint_a: fromRight, joint_b: ofSpider, ratio: -16 / 10 });
  s.drive(ofShaft, (n) => n.g);
  s.drive(ofRight, (n) => n.r);
}
