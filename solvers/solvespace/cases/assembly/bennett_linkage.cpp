#include "sketch.hpp"

static Case c("assembly/bennett-linkage", [](Sketch &s) {
    double t = s.sent["t"];
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0), post = Slvs_AddPoint3D(GIVEN, -20, 0, 0);
    Slvs_Entity y = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 0, 1, 0));
    Slvs_Entity turned = Slvs_AddNormal3D(GIVEN, cos(t / 2), 0, 0, sin(t / 2));
    Part crank = s.part("crank"), coupler = s.part("coupler"), follower = s.part("follower");
    // the far hinge of the crank and of the follower, whose axis leans out of the part's own plane
    auto leaning = [&](const char *name, const Part &p) {
        return Slvs_AddLine3D(SOLVED, p.origin, s.on(name, p, 0, -5, 5 * std::sqrt(3)));
    };

    // the crank on the ground, driven: its frame is a frame put in place at the angle t
    Slvs_Coincident(SOLVED, crank.origin, O, IN_SPACE);
    Slvs_SameOrientation(SOLVED, crank.normal, turned);
    // round the ring
    Slvs_Coincident(SOLVED, coupler.origin, s.on(crank, 10, 0), IN_SPACE);
    s.parallel(leaning("crank", crank), coupler.normal);
    Slvs_Coincident(SOLVED, follower.origin, s.on(coupler, 20, 0), IN_SPACE);
    s.parallel(follower.normal, s.way(coupler, 0, -1));
    // and back to the ground
    Slvs_Coincident(SOLVED, s.on(follower, 10, 0), post, IN_SPACE);
    s.parallel(leaning("follower", follower), y);
});
