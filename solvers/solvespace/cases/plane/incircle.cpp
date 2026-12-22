#include "sketch.hpp"

static Case c("plane/incircle", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.fixed("B"), C = s.fixed("C"), I = s.point("I");
    Slvs_Entity r = Slvs_AddDistance(SOLVED, s.at.at("r")[0], s.page);
    s.named["r"] = {r};
    Slvs_Entity circle = Slvs_AddCircle(SOLVED, s.upright, I, r, s.page);
    Slvs_Tangent(SOLVED, circle, s.line(A, B), s.page);
    Slvs_Tangent(SOLVED, circle, s.line(B, C), s.page);
    Slvs_Tangent(SOLVED, circle, s.line(C, A), s.page);
});
