#include "sketch.hpp"

static Case c("assembly/door-counted", [](Sketch &s) {
    Part door = s.part("door");
    for (double height : {3.0, 17.0}) {
        Slvs_Coincident(SOLVED, s.on("door", door, 0, 0, height), Slvs_AddPoint3D(GIVEN, 0, 0, height), IN_SPACE);
        s.parallel(door.normal, s.upright);
    }
}, true);
