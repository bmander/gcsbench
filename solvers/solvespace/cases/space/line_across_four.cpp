#include "sketch.hpp"

static Case c("space/line-across-four", [](Sketch &s) {
    auto held = [&](const char *a, const char *b) { return s.line(s.fixed(a), s.fixed(b)); };
    Slvs_Entity P = s.point("P"), Q = s.point("Q"), R = s.point("R"), S = s.point("S"), PQ = s.line(P, Q);
    Slvs_Coincident(SOLVED, P, held("A", "B"), IN_SPACE);
    Slvs_Coincident(SOLVED, Q, held("C", "D"), IN_SPACE);
    Slvs_Coincident(SOLVED, R, held("E", "F"), IN_SPACE);
    Slvs_Coincident(SOLVED, S, held("G", "H"), IN_SPACE);
    Slvs_Coincident(SOLVED, R, PQ, IN_SPACE);
    Slvs_Coincident(SOLVED, S, PQ, IN_SPACE);
});
