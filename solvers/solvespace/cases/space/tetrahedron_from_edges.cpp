#include "sketch.hpp"

static Case c("space/tetrahedron-from-edges", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.point("B"), C = s.point("C"), P = s.point("P");
    Slvs_Entity x_axis = Slvs_AddLine3D(GIVEN, A, Slvs_AddPoint3D(GIVEN, 1, 0, 0));
    Slvs_Coincident(SOLVED, B, x_axis, IN_SPACE);
    Slvs_Coincident(SOLVED, C, s.page, IN_SPACE);
    s.distance(A, B, 8);
    s.distance(A, C, 6);
    s.distance(B, C, 10);
    s.distance(A, P, 7);
    s.distance(B, P, 9);
    s.distance(C, P, 7);
});
