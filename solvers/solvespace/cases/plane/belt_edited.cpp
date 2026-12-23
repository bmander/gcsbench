#include "sketch.hpp"

static Case c("plane/belt-edited", [](Sketch &s) {
    Slvs_Entity O = s.fixed("O"), P = s.fixed("P"), Q = s.fixed("Q");
    Slvs_Entity A = s.point("A"), B = s.point("B"), C = s.point("C");
    Slvs_Entity D = s.point("D"), E = s.point("E"), F = s.point("F");
    Slvs_Entity first = s.line(A, B), second = s.line(C, D), third = s.line(E, F);
    s.arc(P, B, C, s.sent["r"], first, second);
    s.arc(Q, D, E, 6, second, third);
    s.arc(O, F, A, 10, third, first);
});
