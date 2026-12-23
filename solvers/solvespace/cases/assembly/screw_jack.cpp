#include "sketch.hpp"

static Case c("assembly/screw-jack", [](Sketch &s) {
    double t = s.sent["t"], turned = 10 * t / (2 * M_PI);
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0);
    Slvs_Entity z_axis = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 0, 0, 1));
    Slvs_Entity front = Slvs_AddWorkplane(GIVEN, O, Slvs_AddNormal3D(GIVEN, M_SQRT1_2, M_SQRT1_2, 0, 0));
    Part screw = s.part("screw"), right = s.part("right"), left = s.part("left"), head = s.part("head");

    // the screw, driven: its frame is a frame put in place at the angle t
    Slvs_SameOrientation(SOLVED, screw.normal, Slvs_AddNormal3D(GIVEN, cos(t / 2), sin(t / 2), 0, 0));
    for (const Part &p : {right, left, head}) Slvs_SameOrientation(SOLVED, p.normal, s.upright);
    // libslvs has no screw: each nut is where the thread has it when the screw has turned so far
    Slvs_Coincident(SOLVED, right.origin, s.on(screw, 52 - turned, 0), IN_SPACE);
    Slvs_Coincident(SOLVED, left.origin, s.on(screw, turned - 52, 0), IN_SPACE);
    // the arms, in the plane of the jack
    Slvs_Coincident(SOLVED, right.origin, front, IN_SPACE);
    Slvs_Coincident(SOLVED, head.origin, z_axis, IN_SPACE);
    for (const Part &nut : {right, left}) {
        s.distance(O, nut.origin, 60);
        s.distance(nut.origin, head.origin, 60);
    }
});
