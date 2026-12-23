#include "sketch.hpp"

static Case c("assembly/scissor-lift-dragged", [](Sketch &s) {
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0);
    Slvs_Entity x = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 1, 0, 0));
    Slvs_Entity y = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 0, 1, 0));
    auto hinge = [&](Slvs_Entity a, const Part &p, Slvs_Entity b, const Part &q) {
        Slvs_Coincident(SOLVED, a, b, IN_SPACE);
        s.parallel(s.way(p, 0, 1), s.way(q, 0, 1));
    };
    std::vector<Part> up, down;
    for (std::string n : {"1", "2", "3", "4"}) {
        up.push_back(s.part("up" + n));
        down.push_back(s.part("down" + n));
    }
    Part platform = s.part("platform");

    // on the ground
    Slvs_Coincident(SOLVED, s.on(up[0], -10, 0), O, IN_SPACE);
    s.parallel(s.way(up[0], 0, 1), y);
    Slvs_Coincident(SOLVED, s.on(down[0], 10, 0), x, IN_SPACE);
    // each pair hinged at its middle, and to the pair below
    for (int i = 0; i < 4; i++) {
        hinge(up[i].origin, up[i], down[i].origin, down[i]);
        if (i == 0) continue;
        hinge(s.on(up[i], -10, 0), up[i], s.on(down[i - 1], -10, 0), down[i - 1]);
        hinge(s.on(down[i], 10, 0), down[i], s.on(up[i - 1], 10, 0), up[i - 1]);
    }
    // the platform
    hinge(platform.origin, platform, s.on(down[3], -10, 0), down[3]);
    Slvs_Coincident(SOLVED, s.on(up[3], 10, 0), s.way(platform, 1, 0), IN_SPACE);

    // the point starts under the pointer, and is moved as little as may be; off the platform's own plane,
    // it is held square above it
    Slvs_Entity grip = Slvs_AddPoint3D(SOLVED, s.sent["px"], s.sent["py"], s.sent["pz"]);
    Slvs_Coincident(SOLVED, grip, s.on(platform, 10, 0), platform.plane);
    Slvs_Distance(SOLVED, grip, platform.plane, 1, IN_SPACE);
    Slvs_MarkDragged(grip);
});
