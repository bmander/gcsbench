#include "sketch.hpp"

static Case c("plane/square-braced-counted", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.point("B"), C = s.point("C"), D = s.point("D");
    Slvs_Horizontal(SOLVED, s.line(A, B), s.page, SLVS_E_NONE);
    s.distance(A, B, 10);
    s.distance(B, C, 10);
    s.distance(C, D, 10);
    s.distance(D, A, 10);
    s.distance(A, C, 14.14);
    s.distance(B, D, 14.14);
}, true);
