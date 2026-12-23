#include "steiner.hpp"

// no signed angle: the first center is on a line put in place at the angle t
static Case c("plane/steiner-chain", [](Sketch &s) {
    double t = s.sent["t"];
    Ring r = ring(s);
    Slvs_Entity arm = Slvs_AddLine2D(GIVEN, r.O, Slvs_AddPoint2D(GIVEN, 20 * cos(t), 20 * sin(t), s.page), s.page);
    Slvs_Coincident(SOLVED, r.C1, arm, s.page);
});
