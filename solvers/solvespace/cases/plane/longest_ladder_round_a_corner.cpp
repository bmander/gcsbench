#include "sketch.hpp"

// As the ladder slides it turns about the point straight in from both its ends; it is shortest where the way there from
// the corner is square to it.
static Case c("plane/longest-ladder-round-a-corner", [](Sketch &s) {
    auto held = [&](double x, double y) { return Slvs_AddPoint2D(GIVEN, x, y, s.page); };
    Slvs_Entity a = s.point("A"), b = s.point("B"), corner = held(27, 64);
    Slvs_Coincident(SOLVED, a, Slvs_AddLine2D(GIVEN, held(0, 0), held(100, 0), s.page), s.page);
    Slvs_Coincident(SOLVED, b, Slvs_AddLine2D(GIVEN, held(0, 0), held(0, 100), s.page), s.page);
    Slvs_Entity ladder = s.line(a, b);
    Slvs_Coincident(SOLVED, corner, ladder, s.page);
    Slvs_Entity center = Slvs_AddPoint2D(SOLVED, s.at["A"][0], s.at["B"][1], s.page);
    Slvs_Vertical(SOLVED, s.line(a, center), s.page, SLVS_E_NONE);
    Slvs_Horizontal(SOLVED, s.line(b, center), s.page, SLVS_E_NONE);
    Slvs_Perpendicular(SOLVED, s.line(corner, center), ladder, s.page, 0);
});
