import { GROUND, O, X, Y } from "../../assembly.js";

export default function (s) {
  const [input, spider, output] = ["input", "spider", "output"].map((name) => s.part(name));
  const lean = (35 * Math.PI) / 180;
  s.drive(s.hinge(GROUND, O, X, input, O, X, Y, Y), (n) => n.t);
  s.hinge(GROUND, O, [Math.cos(lean), Math.sin(lean), 0], output, O, X);
  s.hinge(input, O, Y, spider, O, X);
  s.hinge(output, O, Y, spider, O, Y);
}
