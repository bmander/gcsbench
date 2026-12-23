#include "sketch.hpp"

static Case c("plane/triangle-that-cannot-be", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.point("B"), C = s.point("C");
    Slvs_Horizontal(SOLVED, s.line(A, B), s.page, SLVS_E_NONE);
    s.distance(A, B, 100);
    s.distance(B, C, 59);
    s.distance(C, A, 40);
}, true);
