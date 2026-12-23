#include "sketch.hpp"

static Case c("assembly/iris", [](Sketch &s) {
    double t = s.sent["t"];
    Part drive = s.part("drive");
    Slvs_Coincident(SOLVED, drive.origin, Slvs_AddPoint3D(GIVEN, 0, 0, 0), IN_SPACE);
    Slvs_SameOrientation(SOLVED, drive.normal, Slvs_AddNormal3D(GIVEN, cos(t / 2), 0, 0, sin(t / 2)));
    for (int i = 0; i < 6; i++) {
        double x = cos(i * M_PI / 3), y = sin(i * M_PI / 3);
        Part blade = s.part("b" + std::to_string(i + 1));
        Slvs_Coincident(SOLVED, blade.origin, Slvs_AddPoint3D(GIVEN, 50 * x, 50 * y, 0), IN_SPACE);
        s.parallel(blade.normal, s.upright);
        // the pin in its slot; both are level already, so that only the way across the slot is held
        Slvs_Coincident(SOLVED, s.on(blade, 30, 0), s.way(drive, x, y), drive.plane);
    }
});
