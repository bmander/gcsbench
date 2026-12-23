#include "sketch.hpp"

static Case c("space/mast-on-the-survey-grid", [](Sketch &s) {
    const Numbers o = s.at.at("P0");
    std::vector<Slvs_Entity> P = {s.fixed("P0")};
    for (int i = 1; i <= 10; i++) P.push_back(s.point("P" + std::to_string(i)));
    Slvs_Entity east = Slvs_AddPoint3D(GIVEN, o[0] + 10, o[1], o[2]);
    Slvs_Coincident(SOLVED, P[1], Slvs_AddLine3D(GIVEN, P[0], east), IN_SPACE);
    Slvs_Coincident(SOLVED, P[2], Slvs_AddWorkplane(GIVEN, P[0], s.upright), IN_SPACE);
    for (int i = 0; i < 10; i++) s.distance(P[i], P[i + 1], 10);
    for (int i = 0; i < 9; i++) s.distance(P[i], P[i + 2], 10);
    for (int i = 0; i < 8; i++) s.distance(P[i], P[i + 3], s.sent["w"]);
});
