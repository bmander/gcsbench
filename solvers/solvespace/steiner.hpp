// The ring of six circles between two. libslvs has a tangency of two curves only where they end at one
// point, so two circles touch at a point of both that is on the line of their centers.
#pragma once
#include "sketch.hpp"

struct Ring {
    Slvs_Entity O, C1;
};

inline Ring ring(Sketch &s) {
    auto number = [&](const std::string &r) {
        Slvs_Entity e = Slvs_AddDistance(SOLVED, s.at.at(r)[0], s.page);
        s.named[r] = {e};
        return e;
    };
    auto circle = [&](uint32_t group, Slvs_Entity center, Slvs_Entity radius) {
        return Slvs_AddCircle(group, s.upright, center, radius, s.page);
    };
    struct Round {
        Slvs_Entity circle, center;
        Numbers at;
        double r;
    };
    auto touch = [&](const Round &a, const Round &b, bool inside) {
        double dx = b.at[0] - a.at[0], dy = b.at[1] - a.at[1], d = (inside ? -a.r : a.r) / std::hypot(dx, dy);
        Slvs_Entity at = Slvs_AddPoint2D(SOLVED, a.at[0] + d * dx, a.at[1] + d * dy, s.page);
        Slvs_Coincident(SOLVED, at, a.circle, s.page);
        Slvs_Coincident(SOLVED, at, b.circle, s.page);
        Slvs_Coincident(SOLVED, at, s.line(a.center, b.center), s.page);
    };
    Slvs_Entity O = s.fixed("O"), Q = s.fixed("Q");
    Round inner = {circle(GIVEN, O, Slvs_AddDistance(GIVEN, 10, s.page)), O, s.at.at("O"), 10};
    Round outer = {circle(GIVEN, Q, Slvs_AddDistance(GIVEN, 36, s.page)), Q, s.at.at("Q"), 36};
    std::vector<Round> six;
    for (std::string n : {"1", "2", "3", "4", "5", "6"}) {
        Slvs_Entity C = s.point("C" + n);
        six.push_back({circle(SOLVED, C, number("r" + n)), C, s.at.at("C" + n), s.at.at("r" + n)[0]});
    }
    for (int n = 0; n < 6; n++) {
        touch(six[n], inner, false);
        touch(six[n], outer, true);
        touch(six[n], six[(n + 1) % 6], false);
    }
    return {O, six[0].center};
}
