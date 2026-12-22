#include "sketch.hpp"

static Case c("assembly/block-in-a-corner", [](Sketch &s) {
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0);
    auto wall = [&](double qw, double qx, double qy, double qz) {
        return Slvs_AddWorkplane(GIVEN, O, Slvs_AddNormal3D(GIVEN, qw, qx, qy, qz));
    };
    double h = sqrt(0.5);
    Slvs_Entity floor = s.page, side = wall(h, h, 0, 0), back = wall(h, 0, h, 0);
    Slvs_Entity x = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 1, 0, 0));
    Slvs_Entity y = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 0, 1, 0));

    Part block = s.part("block");
    // each mate: the faces' normals parallel, and a point of one face in the plane of the other
    s.parallel(block.normal, s.upright);
    Slvs_Coincident(SOLVED, block.origin, floor, IN_SPACE);
    s.parallel(s.way(block, 0, 1), y);
    Slvs_Coincident(SOLVED, block.origin, side, IN_SPACE);
    s.parallel(s.way(block, 1, 0), x);
    Slvs_Coincident(SOLVED, block.origin, back, IN_SPACE);
});
