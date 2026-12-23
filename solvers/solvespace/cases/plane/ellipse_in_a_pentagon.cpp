#include "sketch.hpp"

// libslvs has no ellipse. This one is said by a focus: a line touches it where the foot of the square from a
// focus to the line is as far from the center as the end of the long axis is.
static Case c("plane/ellipse-in-a-pentagon", [](Sketch &s) {
    const double corners[5][2] = {{4, -37}, {52, -1}, {70, 50}, {-20, 45}, {-50, -40}};
    Slvs_Entity C = s.point("C"), A = s.point("A"), B = s.point("B");
    // begun where the start's axes put it
    Slvs_Entity focus = Slvs_AddPoint2D(SOLVED, 42.5, 8.3, s.page);
    Slvs_Entity half = s.line(C, A);
    Slvs_Coincident(SOLVED, focus, half, s.page);
    Slvs_Perpendicular(SOLVED, half, s.line(C, B), s.page, 0);
    Slvs_Equal(SOLVED, half, s.line(focus, B), s.page);
    for (int i = 0; i < 5; i++) {
        const double *p = corners[i], *q = corners[(i + 1) % 5];
        Slvs_Entity side = Slvs_AddLine2D(GIVEN, Slvs_AddPoint2D(GIVEN, p[0], p[1], s.page),
                                          Slvs_AddPoint2D(GIVEN, q[0], q[1], s.page), s.page);
        Slvs_Entity foot = Slvs_AddPoint2D(SOLVED, (p[0] + q[0]) / 2, (p[1] + q[1]) / 2, s.page);
        Slvs_Coincident(SOLVED, foot, side, s.page);
        Slvs_Perpendicular(SOLVED, side, s.line(focus, foot), s.page, 0);
        Slvs_Equal(SOLVED, half, s.line(C, foot), s.page);
    }
});
