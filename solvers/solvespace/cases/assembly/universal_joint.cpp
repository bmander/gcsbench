#include "sketch.hpp"

static Case c("assembly/universal-joint", [](Sketch &s) {
    double t = s.sent["t"], a = 35 * M_PI / 180;
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0);
    Slvs_Entity shaft = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, cos(a), sin(a), 0));
    Slvs_Entity turned = Slvs_AddNormal3D(GIVEN, cos(t / 2), sin(t / 2), 0, 0);
    Part input = s.part("input"), spider = s.part("spider"), output = s.part("output");

    // the input in its bearing, driven: its frame is a frame put in place at the angle t
    Slvs_Coincident(SOLVED, input.origin, O, IN_SPACE);
    Slvs_SameOrientation(SOLVED, input.normal, turned);
    // the spider's arms in the two yokes
    Slvs_Coincident(SOLVED, spider.origin, input.origin, IN_SPACE);
    s.parallel(s.way(spider, 1, 0), s.way(input, 0, 1));
    Slvs_Coincident(SOLVED, output.origin, spider.origin, IN_SPACE);
    s.parallel(s.way(output, 0, 1), s.way(spider, 0, 1));
    // the output in its bearing
    Slvs_Coincident(SOLVED, output.origin, O, IN_SPACE);
    s.parallel(s.way(output, 1, 0), shaft);
});
