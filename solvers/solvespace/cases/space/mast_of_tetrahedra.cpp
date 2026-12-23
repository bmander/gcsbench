#include "sketch.hpp"

static Case c("space/mast-of-tetrahedra", [](Sketch &s) {
    std::vector<Slvs_Entity> P = {s.fixed("P0")};
    for (int i = 1; i <= 22; i++) P.push_back(s.point("P" + std::to_string(i)));
    Slvs_Entity x_axis = Slvs_AddLine3D(GIVEN, P[0], Slvs_AddPoint3D(GIVEN, 1, 0, 0));
    Slvs_Coincident(SOLVED, P[1], x_axis, IN_SPACE);
    Slvs_Coincident(SOLVED, P[2], s.page, IN_SPACE);
    for (int i = 0; i < 22; i++) s.distance(P[i], P[i + 1], 10);
    for (int i = 0; i < 21; i++) s.distance(P[i], P[i + 2], 10);
    for (int i = 0; i < 20; i++) s.distance(P[i], P[i + 3], s.sent["w"]);
});
