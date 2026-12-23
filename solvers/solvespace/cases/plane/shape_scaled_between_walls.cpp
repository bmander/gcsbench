#include "sketch.hpp"

// libslvs has no scalable set: every other point is held by its angle at A, from AB, and by how far from A it
// is, as a multiple of AB.
static Case c("plane/shape-scaled-between-walls", [](Sketch &s) {
    Slvs_Entity A = s.point("A"), B = s.point("B"), C = s.point("C"), D = s.point("D"), E = s.point("E");
    Slvs_Entity AB = s.line(A, B);
    auto hold = [&](Slvs_Entity P, double x, double y) {
        Slvs_Entity AP = s.line(A, P);
        Slvs_Angle(SOLVED, AB, AP, (atan2(y, x) - atan2(1, 4)) * 180 / M_PI, s.page, 0);
        Slvs_Ratio(SOLVED, AP, AB, std::hypot(x, y) / std::hypot(4, 1), s.page);
    };
    hold(C, 3, 4);
    hold(D, -1, 3);
    hold(E, 2, 2);
    auto wall = [&](Slvs_Entity P, double x0, double y0, double x1, double y1) {
        Slvs_Coincident(SOLVED, P, Slvs_AddLine2D(GIVEN, Slvs_AddPoint2D(GIVEN, x0, y0, s.page),
                                                 Slvs_AddPoint2D(GIVEN, x1, y1, s.page), s.page), s.page);
    };
    double d = s.sent["d"];
    wall(A, 0, 0, 100, 0);
    wall(B, d, 0, d, 100);
    wall(C, 0, 90, 100, 70);
    wall(D, 0, 0, 0, 100);
});
