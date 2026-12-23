#include "sketch.hpp"

// libslvs has no conics. A line touches one where a focus and its mirror image in the line are seen as a mirror
// would show them: the image is on the directrix, square below the point, for the parabola; for the hyperbola
// it is as far from the other focus as the difference of the distances, and on the way to the point.
static Case c("plane/line-touching-two-conics", [](Sketch &s) {
    auto held = [&](double x, double y) { return Slvs_AddPoint2D(GIVEN, x, y, s.page); };
    auto free = [&](double x, double y) { return Slvs_AddPoint2D(SOLVED, x, y, s.page); };
    Slvs_Entity P = s.point("P"), Q = s.point("Q"), touch = s.line(P, Q);
    Slvs_Entity F = held(0, 10), G = held(10, 37.875), H = held(50, 37.875);
    Slvs_Entity below = free(18, -10), image = free(42, 40);
    Slvs_Coincident(SOLVED, below, Slvs_AddLine2D(GIVEN, held(0, -10), held(50, -10), s.page), s.page);
    Slvs_Vertical(SOLVED, s.line(P, below), s.page, SLVS_E_NONE);
    Slvs_Symmetric(SOLVED, F, below, touch, s.page);
    Slvs_Symmetric(SOLVED, H, image, touch, s.page);
    s.distance(G, image, 32);
    Slvs_Coincident(SOLVED, Q, s.line(G, image), s.page);
});
