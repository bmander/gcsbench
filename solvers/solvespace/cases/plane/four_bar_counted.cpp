#include "sketch.hpp"

static Case c("plane/four-bar-counted", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), D = s.fixed("D"), B = s.point("B"), C = s.point("C");
    s.distance(A, B, 10);
    s.distance(B, C, 35);
    s.distance(D, C, 25);
}, true);
