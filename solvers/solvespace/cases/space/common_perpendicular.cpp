#include "sketch.hpp"

static Case c("space/common-perpendicular", [](Sketch &s) {
    Slvs_Entity AB = s.line(s.fixed("A"), s.fixed("B")), CD = s.line(s.fixed("C"), s.fixed("D"));
    Slvs_Entity P = s.point("P"), Q = s.point("Q"), PQ = s.line(P, Q);
    Slvs_Coincident(SOLVED, P, AB, IN_SPACE);
    Slvs_Coincident(SOLVED, Q, CD, IN_SPACE);
    Slvs_AddConstraint(SOLVED, SLVS_C_PERPENDICULAR, IN_SPACE, 0, SLVS_E_NONE, SLVS_E_NONE, PQ, AB,
                       SLVS_E_NONE, SLVS_E_NONE, 0, 0);
    Slvs_AddConstraint(SOLVED, SLVS_C_PERPENDICULAR, IN_SPACE, 0, SLVS_E_NONE, SLVS_E_NONE, PQ, CD,
                       SLVS_E_NONE, SLVS_E_NONE, 0, 0);
});
