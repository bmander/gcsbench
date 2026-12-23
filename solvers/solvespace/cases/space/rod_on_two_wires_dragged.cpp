#include "sketch.hpp"

// dragged as its window does it, the end trails the pointer where the rod is square to the wire: it is held there
static Case c("space/rod-on-two-wires-dragged", [](Sketch &s) {
    s.at["P"] = {s.sent["px"], s.sent["py"], s.sent["pz"]};
    Slvs_Entity AB = s.line(s.fixed("A"), s.fixed("B")), CD = s.line(s.fixed("C"), s.fixed("D"));
    Slvs_Entity P = s.point("P"), Q = s.point("Q");
    Slvs_Coincident(SOLVED, P, AB, IN_SPACE);
    Slvs_Coincident(SOLVED, Q, CD, IN_SPACE);
    s.distance(P, Q, 25);
    Slvs_Dragged(SOLVED, P, IN_SPACE);
});
