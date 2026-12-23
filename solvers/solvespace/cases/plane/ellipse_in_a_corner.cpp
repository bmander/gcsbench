#include "sketch.hpp"

// libslvs has no ellipse. This one is said by its foci: a line touches it where the foot of the square from a
// focus to the line is half the long axis from the center, and the two foci see the point of contact as a
// mirror would.
static Case c("plane/ellipse-in-a-corner", [](Sketch &s) {
    double phi = s.sent.at("phi"), dx = std::cos(phi), dy = std::sin(phi);
    const Numbers c = s.at.at("C");
    Slvs_Entity C = s.point("C"), A = s.point("A"), B = s.point("B");
    auto free = [&](double x, double y) { return Slvs_AddPoint2D(SOLVED, x, y, s.page); };
    // the long axis runs along a line put at the angle
    auto along = [&](Slvs_Entity to, double x, double y, double l) {
        Slvs_Entity way = Slvs_AddLine2D(GIVEN, Slvs_AddPoint2D(GIVEN, 0, 0, s.page), Slvs_AddPoint2D(GIVEN, x, y, s.page), s.page);
        Slvs_Parallel(SOLVED, s.line(C, to), way, s.page);
        s.distance(C, to, l);
    };
    Slvs_Entity F = free(c[0] + 40 * dx, c[1] + 40 * dy), G = free(c[0] - 40 * dx, c[1] - 40 * dy);
    along(A, dx, dy, 50);
    along(B, -dy, dx, 30);
    along(F, dx, dy, 40);
    Slvs_Midpoint(SOLVED, C, s.line(F, G), s.page);

    Slvs_Entity O = Slvs_AddPoint2D(GIVEN, 0, 0, s.page);
    auto touch = [&](const std::string &name, double x, double y) {
        Slvs_Entity side = Slvs_AddLine2D(GIVEN, O, Slvs_AddPoint2D(GIVEN, 90 * x, 90 * y, s.page), s.page);
        double fx = c[0] + 40 * dx, fy = c[1] + 40 * dy;
        Slvs_Entity foot = free(fx * x, fy * y), image = free(fx * (2 * x - 1), fy * (2 * y - 1)), P = s.point(name);
        Slvs_Coincident(SOLVED, foot, side, s.page);
        Slvs_Midpoint(SOLVED, foot, s.line(F, image), s.page);
        Slvs_Perpendicular(SOLVED, s.line(F, image), side, s.page, 0);
        s.distance(C, foot, 50);
        Slvs_Coincident(SOLVED, P, side, s.page);
        Slvs_Coincident(SOLVED, P, s.line(G, image), s.page);
    };
    touch("P", 1, 0);
    touch("Q", 0, 1);
});
