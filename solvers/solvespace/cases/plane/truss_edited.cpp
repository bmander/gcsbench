#include "sketch.hpp"

static Case c("plane/truss-edited", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.point("B"), C = s.point("C"), D = s.point("D"), E = s.point("E");
    Slvs_Horizontal(SOLVED, A, s.page, B);
    s.distance(A, B, s.sent["w"]);
    s.distance(A, C, 10);
    s.distance(B, C, 10);
    s.distance(C, D, 10);
    s.distance(B, D, 10);
    s.distance(D, E, 10);
    s.distance(B, E, 10);
});
