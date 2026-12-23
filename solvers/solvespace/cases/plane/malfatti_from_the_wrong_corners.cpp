#include "sketch.hpp"

// libslvs has a tangency of two curves only where they end at one point, so two circles touch at a point of
// both that is on the line of their centers
static Case c("plane/malfatti-from-the-wrong-corners", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.fixed("B"), C = s.fixed("C");
    Slvs_Entity AB = s.line(A, B), BC = s.line(B, C), CA = s.line(C, A);
    struct Round {
        Slvs_Entity circle, center;
        Numbers at;
    };
    auto round = [&](const std::string &center, const std::string &r, Slvs_Entity one, Slvs_Entity other) {
        Slvs_Entity p = s.point(center), radius = Slvs_AddDistance(SOLVED, s.at.at(r)[0], s.page);
        s.named[r] = {radius};
        Slvs_Entity e = Slvs_AddCircle(SOLVED, s.upright, p, radius, s.page);
        Slvs_Tangent(SOLVED, e, one, s.page);
        Slvs_Tangent(SOLVED, e, other, s.page);
        return Round{e, p, s.at.at(center)};
    };
    auto touch = [&](const Round &a, const Round &b) {
        Slvs_Entity at = Slvs_AddPoint2D(SOLVED, (a.at[0] + b.at[0]) / 2, (a.at[1] + b.at[1]) / 2, s.page);
        Slvs_Coincident(SOLVED, at, a.circle, s.page);
        Slvs_Coincident(SOLVED, at, b.circle, s.page);
        Slvs_Coincident(SOLVED, at, s.line(a.center, b.center), s.page);
    };
    Round P = round("P", "r1", CA, AB), Q = round("Q", "r2", AB, BC), R = round("R", "r3", BC, CA);
    touch(P, Q);
    touch(Q, R);
    touch(R, P);
});
