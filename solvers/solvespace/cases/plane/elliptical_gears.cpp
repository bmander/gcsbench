#include "sketch.hpp"

// libslvs has no ellipse, and no rolling. Where the two ellipses touch, each is the other's mirror image, so the
// way from focus to focus is straight, and each focus is as far from there as the other gear's shaft.
static Case c("plane/elliptical-gears", [](Sketch &s) {
    double t = s.sent["t"];
    Slvs_Entity O1 = Slvs_AddPoint2D(GIVEN, 0, 0, s.page), O2 = Slvs_AddPoint2D(GIVEN, 100, 0, s.page);
    Slvs_Entity F1 = s.fixed("F1", {60 * cos(t), 60 * sin(t)}), F2 = s.point("F2"), T = s.point("T");
    Slvs_Coincident(SOLVED, T, s.line(O1, O2), s.page);
    Slvs_Equal(SOLVED, s.line(T, F1), s.line(T, O2), s.page);
    Slvs_Equal(SOLVED, s.line(T, F2), s.line(T, O1), s.page);
    Slvs_Coincident(SOLVED, F2, s.line(F1, T), s.page);
});
