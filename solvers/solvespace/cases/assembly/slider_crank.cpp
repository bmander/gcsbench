#include "sketch.hpp"

static Case c("assembly/slider-crank", [](Sketch &s) {
    double t = s.sent["t"];
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0);
    Slvs_Entity x_axis = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 1, 0, 0));
    Slvs_Entity turned = Slvs_AddNormal3D(GIVEN, cos(t / 2), 0, 0, sin(t / 2));
    Part crank = s.part("crank"), rod = s.part("rod"), piston = s.part("piston");

    // the crank on its shaft, driven: its frame is a frame put in place at the angle t
    Slvs_Coincident(SOLVED, crank.origin, O, IN_SPACE);
    Slvs_SameOrientation(SOLVED, crank.normal, turned);
    // the crank's pin
    Slvs_Coincident(SOLVED, rod.origin, s.on(crank, 10, 0), IN_SPACE);
    s.parallel(rod.normal, crank.normal);
    // the piston's pin
    Slvs_Coincident(SOLVED, piston.origin, s.on(rod, 30, 0), IN_SPACE);
    s.parallel(piston.normal, rod.normal);
    // the piston in its bore
    Slvs_Coincident(SOLVED, piston.origin, x_axis, IN_SPACE);
    Slvs_SameOrientation(SOLVED, piston.normal, s.upright);
});
