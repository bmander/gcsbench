#include "sketch.hpp"

static Case c("plane/girder-curled", [](Sketch &s) {
    std::vector<Slvs_Entity> P = {s.fixed("P0")};
    for (int i = 1; i <= 100; i++) P.push_back(s.point("P" + std::to_string(i)));
    Slvs_Horizontal(SOLVED, s.line(P[0], P[2]), s.page, SLVS_E_NONE);
    for (int i = 0; i < 100; i++) s.distance(P[i], P[i + 1], 10);
    for (int i = 0; i < 99; i++) s.distance(P[i], P[i + 2], i % 2 ? s.sent["w"] : 10);
});
