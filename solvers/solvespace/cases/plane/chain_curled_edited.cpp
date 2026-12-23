#include "sketch.hpp"

static Case c("plane/chain-curled-edited", [](Sketch &s) {
    std::vector<Slvs_Entity> P = {s.fixed("P0")}, links;
    for (int i = 1; i <= 12; i++) P.push_back(s.point("P" + std::to_string(i)));
    for (int i = 0; i < 12; i++) {
        links.push_back(s.line(P[i], P[i + 1]));
        s.distance(P[i], P[i + 1], 10);
    }
    Slvs_Horizontal(SOLVED, links[0], s.page, SLVS_E_NONE);
    for (int i = 0; i < 11; i++)
        Slvs_Angle(SOLVED, links[i], links[i + 1], s.sent["a"] * 180 / M_PI, s.page, 0);
});
