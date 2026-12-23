#include "sketch.hpp"

// the corner starts under the pointer, and is held there
static Case c("plane/rounded-rectangle-dragged", [](Sketch &s) {
    s.at["M"] = {s.sent["px"], s.sent["py"]};
    Slvs_Entity K = s.fixed("K"), L = s.point("L"), M = s.point("M"), N = s.point("N");
    Slvs_Entity A = s.point("A"), B = s.point("B"), C = s.point("C"), D = s.point("D");
    Slvs_Entity E = s.point("E"), F = s.point("F"), G = s.point("G"), H = s.point("H");
    Slvs_Entity bottom = s.line(A, B), right = s.line(C, D), top = s.line(E, F), left = s.line(G, H);
    Slvs_Horizontal(SOLVED, bottom, s.page, SLVS_E_NONE);
    Slvs_Vertical(SOLVED, right, s.page, SLVS_E_NONE);
    Slvs_Horizontal(SOLVED, top, s.page, SLVS_E_NONE);
    Slvs_Vertical(SOLVED, left, s.page, SLVS_E_NONE);
    s.arc(L, B, C, 5, bottom, right);
    s.arc(M, D, E, 5, right, top);
    s.arc(N, F, G, 5, top, left);
    s.arc(K, H, A, 5, left, bottom);
    Slvs_Dragged(SOLVED, M, s.page);
});
