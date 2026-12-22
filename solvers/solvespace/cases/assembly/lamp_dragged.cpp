#include "sketch.hpp"

// libslvs has no point fixed off a part's own plane, so one is a free point, held square above the
// part's (x, 0) at a signed distance from that plane.
static Slvs_Entity over(Sketch &s, const char *name, const Part &p, double x, double z) {
    const Numbers &q = s.at.at(name);  // where the last frame left the part: a turn about y
    double u = 1 - 2 * q[5] * q[5], w = 2 * q[3] * q[5];
    Slvs_Entity e = Slvs_AddPoint3D(SOLVED, q[0] + x * u + z * w, q[1], q[2] - x * w + z * u);
    Slvs_Coincident(SOLVED, e, s.on(p, x, 0), p.plane);
    Slvs_Distance(SOLVED, e, p.plane, z, IN_SPACE);
    return e;
}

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
    hinge(link.origin, link, over(s, "elbow", elbow, 0, 4), elbow);
    hinge(head.origin, head, s.on(boom, 20, 0), boom);
    hinge(over(s, "head", head, 0, 4), head, s.on(link, 20, 0), link);

    // the bulb starts under the pointer, and is moved as little as may be
    Slvs_Entity bulb = Slvs_AddPoint3D(SOLVED, s.sent["px"], s.sent["py"], s.sent["pz"]);
    Slvs_Coincident(SOLVED, bulb, s.on(head, 6, 0), head.plane);
    Slvs_Distance(SOLVED, bulb, head.plane, -2, IN_SPACE);
    Slvs_MarkDragged(bulb);
});
