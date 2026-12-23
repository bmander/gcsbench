#include "sketch.hpp"

// SolveSpace's parallel lines may run opposite ways, and near the zenith the tube turns over from one to the
// other: here the tube is held by three of its points, which cannot
static Case c("assembly/telescope-near-zenith", [](Sketch &s) {
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0);
    Slvs_Entity star = Slvs_AddPoint3D(GIVEN, 10 * s.sent["ux"], 10 * s.sent["uy"], 10 + 10 * s.sent["uz"]);
    Part fork = s.part("fork"), tube = s.part("tube");

    // the fork on its pillar
    Slvs_Coincident(SOLVED, fork.origin, O, IN_SPACE);
    s.parallel(fork.normal, s.upright);
    // the tube between its arms, and on the star
    Slvs_Coincident(SOLVED, tube.origin, s.on("fork", fork, 0, 0, 10), IN_SPACE);
    Slvs_Coincident(SOLVED, s.on(tube, 0, 4), s.on("fork", fork, 0, 4, 10), IN_SPACE);
    Slvs_Coincident(SOLVED, s.on(tube, 10, 0), star, IN_SPACE);
});
