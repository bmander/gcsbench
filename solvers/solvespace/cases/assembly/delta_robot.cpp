#include "sketch.hpp"

static Case c("assembly/delta-robot", [](Sketch &s) {
    Part platform = s.part("platform");
    for (int i = 0; i < 3; i++) {
        std::string n = std::to_string(i + 1);
        double b = i * 2 * M_PI / 3, t = s.sent["t" + n], x = cos(b), y = sin(b);
        Part arm = s.part("arm" + n);
        // the arm on its shaft, driven: its frame is a frame put in place at the angle t
        Slvs_Coincident(SOLVED, arm.origin, Slvs_AddPoint3D(GIVEN, 10 * x, 10 * y, 0), IN_SPACE);
        Slvs_SameOrientation(SOLVED, arm.normal, Slvs_AddNormal3D(GIVEN,
            cos(b / 2) * cos(t / 2), -sin(b / 2) * sin(t / 2), cos(b / 2) * sin(t / 2), sin(b / 2) * cos(t / 2)));
        // its two rods
        for (int side : {2, -2})
            Slvs_Distance(SOLVED, s.on(arm, 8, side), s.on(platform, 4 * x - side * y, 4 * y + side * x), 20, IN_SPACE);
    }
});
