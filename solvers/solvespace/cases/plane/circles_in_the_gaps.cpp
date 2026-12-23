#include "sketch.hpp"

// libslvs has a tangency of two curves only where they end at one point, so two circles touch at a point of
// both that is on the line of their centers
static Case c("plane/circles-in-the-gaps", [](Sketch &s) {
    struct Round {
        Slvs_Entity circle, center;
        double x, y, r;
    };
    auto held = [&](double x, double y, double r) {
        Slvs_Entity p = Slvs_AddPoint2D(GIVEN, x, y, s.page);
        return Round{Slvs_AddCircle(GIVEN, s.upright, p, Slvs_AddDistance(GIVEN, r, s.page), s.page), p, x, y, r};
    };
    // the point starts where the way from the larger's center to the smaller's leaves the larger
    auto touch = [&](const Round &a, const Round &b) {
        double d = hypot(b.x - a.x, b.y - a.y), part = d > 0 ? a.r / d : 0;
        Slvs_Entity at = Slvs_AddPoint2D(SOLVED, a.x + part * (b.x - a.x), a.y + part * (b.y - a.y), s.page);
        Slvs_Coincident(SOLVED, at, a.circle, s.page);
        Slvs_Coincident(SOLVED, at, b.circle, s.page);
        Slvs_Coincident(SOLVED, at, s.line(a.center, b.center), s.page);
    };
    // each touches the three before it
    std::vector<Round> row = {held(0, 0, 60), held(-30, 0, 30), held(30, 0, 30)};
    for (int i = 0; i < 8; i++) {
        std::string n = std::to_string(i);
        const Numbers &at = s.at.at("P" + n);
        double r = s.at.at("r" + n)[0];
        Slvs_Entity p = s.point("P" + n), radius = Slvs_AddDistance(SOLVED, r, s.page);
        s.named["r" + n] = {radius};
        row.push_back({Slvs_AddCircle(SOLVED, s.upright, p, radius, s.page), p, at[0], at[1], r});
        for (int j = i; j < i + 3; j++) touch(row[j], row.back());
    }
});
