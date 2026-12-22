#include "sketch.hpp"

static Case c("plane/right-triangle-conflicts", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.point("B"), C = s.point("C");
    Slvs_Horizontal(SOLVED, A, s.page, B);
    s.distance(A, B, 3);
    s.distance(B, C, 4);
    s.distance(A, C, 6);
    Slvs_Perpendicular(SOLVED, s.line(A, B), s.line(B, C), s.page, 0);
}, true);
