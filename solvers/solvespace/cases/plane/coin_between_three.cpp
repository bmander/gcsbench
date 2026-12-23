#include "sketch.hpp"

// libslvs has a tangency of two curves only where they end at one point, so the coin touches each other one
// at a point: on the coin, on the line of the two centers, and as far from the other's center as its radius
static Case c("plane/coin-between-three", [](Sketch &s) {
    Slvs_Entity P = s.point("P"), r = Slvs_AddDistance(SOLVED, s.at.at("r")[0], s.page);
    s.named["r"] = {r};
    Slvs_Entity coin = Slvs_AddCircle(SOLVED, s.upright, P, r, s.page);
    for (auto [name, radius] : {std::pair{"A", 23.0}, {"B", 46.0}, {"C", 69.0}}) {
        double dx = s.at["P"][0] - s.at[name][0], dy = s.at["P"][1] - s.at[name][1];
        double d = 1 - s.at["r"][0] / std::hypot(dx, dy);
        Slvs_Entity touch = Slvs_AddPoint2D(SOLVED, s.at[name][0] + d * dx, s.at[name][1] + d * dy, s.page);
        Slvs_Entity center = s.fixed(name);
        Slvs_Coincident(SOLVED, touch, coin, s.page);
        Slvs_Coincident(SOLVED, touch, s.line(center, P), s.page);
        s.distance(center, touch, radius);
    }
});
