#include "sketch.hpp"

// Each link hangs along the pull in it. The pulls are drawn beside the chain, from one point to places a link's weight
// apart up a line: the pull has the same way across at every link, and one weight more up with each.
static Case c("plane/hanging-chain", [](Sketch &s) {
    Slvs_Entity pole = s.at.count("pole") ? s.point("pole") : s.put("pole", {-10, -80}, SOLVED);
    Slvs_Entity last = s.fixed("P0");
    for (int k = 0; k < 20; k++) {
        std::string name = "P" + std::to_string(k + 1);
        Slvs_Entity next = k == 19 ? s.fixed(name) : s.point(name);
        s.distance(last, next, 10);
        Slvs_Entity pull = s.line(pole, Slvs_AddPoint2D(GIVEN, 0, -100 + 10 * k, s.page));
        Slvs_Parallel(SOLVED, s.line(last, next), pull, s.page);
        last = next;
    }
});
