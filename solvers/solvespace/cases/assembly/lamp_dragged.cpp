#include "sketch.hpp"

static Case c("assembly/lamp-dragged", [](Sketch &s) {
    Slvs_Entity O = Slvs_AddPoint3D(GIVEN, 0, 0, 0);
    Slvs_Entity y = Slvs_AddLine3D(GIVEN, O, Slvs_AddPoint3D(GIVEN, 0, 1, 0));
    Part arm = s.part("arm"), stay = s.part("stay"), elbow = s.part("elbow");
    Part boom = s.part("boom"), link = s.part("link"), head = s.part("head");
    auto hinge = [&](Slvs_Entity a, const Part &p, Slvs_Entity b, const Part &q) {
        Slvs_Coincident(SOLVED, a, b, IN_SPACE);
        s.parallel(s.way(p, 0, 1), s.way(q, 0, 1));
    };

    // on the desk
    Slvs_Coincident(SOLVED, arm.origin, O, IN_SPACE);
    s.parallel(s.way(arm, 0, 1), y);
    Slvs_Coincident(SOLVED, stay.origin, Slvs_AddPoint3D(GIVEN, -4, 0, 0), IN_SPACE);
    s.parallel(s.way(stay, 0, 1), y);
    // the lower parallelogram, and the upper
    hinge(elbow.origin, elbow, s.on(arm, 20, 0), arm);
    hinge(s.on(elbow, -4, 0), elbow, s.on(stay, 20, 0), stay);
    hinge(boom.origin, boom, elbow.origin, elbow);
    hinge(link.origin, link, s.on("elbow", elbow, 0, 0, 4), elbow);
    hinge(head.origin, head, s.on(boom, 20, 0), boom);
    hinge(s.on("head", head, 0, 0, 4), head, s.on(link, 20, 0), link);

    // the bulb starts under the pointer, and is moved as little as may be
    Slvs_Entity bulb = Slvs_AddPoint3D(SOLVED, s.sent["px"], s.sent["py"], s.sent["pz"]);
    Slvs_Coincident(SOLVED, bulb, s.on(head, 6, 0), head.plane);
    Slvs_Distance(SOLVED, bulb, head.plane, -2, IN_SPACE);
    Slvs_MarkDragged(bulb);
});
