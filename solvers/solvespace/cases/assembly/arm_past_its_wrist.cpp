#include "sketch.hpp"

static Case c("assembly/arm-past-its-wrist", [](Sketch &s) {
    Part turret = s.part("turret"), upper = s.part("upper"), fore = s.part("fore");
    Part roll = s.part("roll"), pitch = s.part("pitch"), tool = s.part("tool");
    // a hinge along the direction (x, y) of both parts, through the second's origin
    auto hinge = [&](Slvs_Entity at, const Part &p, const Part &q, double x, double y) {
        Slvs_Coincident(SOLVED, q.origin, at, IN_SPACE);
        s.parallel(s.way(p, x, y), s.way(q, x, y));
    };
    Slvs_Coincident(SOLVED, turret.origin, Slvs_AddPoint3D(GIVEN, 0, 0, 0), IN_SPACE);
    s.parallel(turret.normal, s.upright);
    hinge(s.on("turret", turret, 0, 0, 40), turret, upper, 0, 1);
    hinge(s.on(upper, 50, 0), upper, fore, 0, 1);
    hinge(s.on(fore, 50, 0), fore, roll, 1, 0);
    hinge(roll.origin, roll, pitch, 0, 1);
    hinge(pitch.origin, pitch, tool, 1, 0);
    // the tool, carried without being turned: its x axis along (0.8, 0, -0.6), and its y axis the world's
    double half = std::atan2(0.6, 0.8) / 2;
    Slvs_Coincident(SOLVED, tool.origin, Slvs_AddPoint3D(GIVEN, 80, s.sent["py"], 44), IN_SPACE);
    Slvs_SameOrientation(SOLVED, tool.normal, Slvs_AddNormal3D(GIVEN, cos(half), 0, sin(half), 0));
});
