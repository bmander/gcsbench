#include "sketch.hpp"

static Case c("assembly/kaleidocycle", [](Sketch &s) {
    double t = s.sent["t"];
    std::vector<Part> link;
    for (std::string n : {"1", "2", "3", "4", "5", "6"}) link.push_back(s.part("link" + n));
    // the first on the ground
    Slvs_Coincident(SOLVED, link[0].origin, Slvs_AddPoint3D(GIVEN, 0, 0, 0), IN_SPACE);
    Slvs_SameOrientation(SOLVED, link[0].normal, s.upright);
    // the second driven: its frame is a frame put in place, at the angle t about the hinge, which is along -y
    double r = std::sqrt(0.5), h = -t / 2;
    Slvs_Coincident(SOLVED, link[1].origin, s.on(link[0], 10, 0), IN_SPACE);
    Slvs_SameOrientation(SOLVED, link[1].normal,
                         Slvs_AddNormal3D(GIVEN, r * cos(h), r * cos(h), r * sin(h), -r * sin(h)));
    // and round the ring
    for (int i = 1; i < 6; i++) {
        const Part &next = link[(i + 1) % 6];
        Slvs_Coincident(SOLVED, next.origin, s.on(link[i], 10, 0), IN_SPACE);
        s.parallel(next.normal, s.way(link[i], 0, i % 2 ? 1 : -1));
    }
});
