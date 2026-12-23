#include "sketch.hpp"

static Case c("plane/rods-straight-counted", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.fixed("B"), C = s.point("C");
    s.distance(A, C, 6);
    s.distance(C, B, 4);
}, true);
