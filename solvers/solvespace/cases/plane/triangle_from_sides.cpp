#include "sketch.hpp"

static Case c("plane/triangle-from-sides", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.point("B"), C = s.point("C");
    Slvs_Horizontal(SOLVED, A, s.page, B);
    s.distance(A, B, 14);
    s.distance(A, C, 13);
    s.distance(B, C, 15);
});
