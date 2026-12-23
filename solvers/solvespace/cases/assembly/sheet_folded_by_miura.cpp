#include "sketch.hpp"

static Case c("assembly/sheet-folded-by-miura", [](Sketch &s) {
    std::vector<Part> f;
    for (int k = 0; k < 36; k++) f.push_back(s.part("f" + std::to_string(k)));
    double up = 10 * sqrt(3);
    auto meet = [&](Slvs_Entity a, Slvs_Entity b) { Slvs_Coincident(SOLVED, a, b, IN_SPACE); };
    // held at one corner, on the x axis at another, and on the ground at a third
    meet(f[0].origin, Slvs_AddPoint3D(GIVEN, 0, 0, 0));
    meet(s.on(f[5], 20, 0), Slvs_AddPoint3D(GIVEN, s.sent["w"], 0, 0));
    meet(f[24].origin, s.page);
    // a hinge is the two corners at its ends
    for (int k = 0; k < 36; k++) {
        double lean = k % 2 ? -10 : 10;
        if (k % 6 < 5) {
            meet(f[k + 1].origin, s.on(f[k], 20, 0));
            meet(s.on(f[k + 1], -lean, up), s.on(f[k], 20 + lean, up));
        }
        if (k < 30) {
            meet(f[k + 6].origin, s.on(f[k], lean, up));
            meet(s.on(f[k + 6], 20, 0), s.on(f[k], 20 + lean, up));
        }
    }
});
