#include "sketch.hpp"

// The tip starts under the pointer, and is moved as little as may be.
static Case c("plane/butterfly-dragged", [](Sketch &s) {
    s.at["A"] = {s.sent["px"], s.sent["py"]};
    Slvs_Entity O = Slvs_AddPoint2D(GIVEN, 0, 0, s.page);
    Slvs_Entity M = s.point("M"), A = s.point("A"), B = s.point("B"), C = s.point("C"), D = s.point("D");
    Slvs_Entity body = s.line(O, M);
    s.distance(O, M, 40);
    s.distance(M, A, 30);
    s.distance(O, C, 32);
    s.distance(A, C, 28);
    Slvs_Symmetric(SOLVED, A, B, body, s.page);
    Slvs_Symmetric(SOLVED, C, D, body, s.page);
    Slvs_MarkDragged(A);
});
