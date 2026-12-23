#include "sketch.hpp"

static Case c("assembly/sarrus-dragged", [](Sketch &s) {
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0);
    // the top starts under the pointer, and its origin is moved as little as may be
    int i = 0;
    for (const char *k : {"px", "py", "pz"}) s.at["top"][i++] = s.sent[k];
    Part top = s.part("top");
    auto pair = [&](const std::string &n, Slvs_Entity foot, Slvs_Entity way, Slvs_Entity head, Slvs_Entity head_way) {
        Part lower = s.part("lower" + n), upper = s.part("upper" + n);
        Slvs_Coincident(SOLVED, lower.origin, foot, IN_SPACE);
        s.parallel(s.way(lower, 0, 1), way);
        Slvs_Coincident(SOLVED, upper.origin, s.on(lower, 15, 0), IN_SPACE);
        s.parallel(s.way(upper, 0, 1), s.way(lower, 0, 1));
        Slvs_Coincident(SOLVED, s.on(upper, 15, 0), head, IN_SPACE);
        s.parallel(s.way(upper, 0, 1), head_way);
    };
    pair("1", Slvs_AddPoint3D(GIVEN, 10, 0, 0), Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 0, 1, 0)),
         s.on(top, 10, 0), s.way(top, 0, 1));
    pair("2", Slvs_AddPoint3D(GIVEN, 0, 10, 0), Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, -1, 0, 0)),
         s.on(top, 0, 10), s.way(top, -1, 0));
    Slvs_Dragged(SOLVED, top.origin, IN_SPACE);
});
