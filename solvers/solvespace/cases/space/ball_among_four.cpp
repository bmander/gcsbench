#include "sketch.hpp"

// libslvs has no surface but a plane, so the ball touches each of the four along a radius that is drawn: a line
// from its center, as long as the drop to the plane, that ends where the surface is nearest
static Case c("space/ball-among-four", [](Sketch &s) {
    const Numbers o = s.at.at("O");
    double r = s.at.at("r")[0];
    Slvs_Entity O = s.point("O");
    auto held = [](double x, double y, double z) { return Slvs_AddPoint3D(GIVEN, x, y, z); };
    auto free = [](double x, double y, double z) { return Slvs_AddPoint3D(SOLVED, x, y, z); };
    auto square = [](Slvs_Entity a, Slvs_Entity b) {
        Slvs_AddConstraint(SOLVED, SLVS_C_PERPENDICULAR, IN_SPACE, 0, SLVS_E_NONE, SLVS_E_NONE, a, b,
                           SLVS_E_NONE, SLVS_E_NONE, 0, 0);
    };

    // the plane: D is straight below O, and the drop is the radius, shown by a circle about D
    Slvs_Entity D = free(o[0], o[1], 0), drop = s.line(O, D);
    Slvs_Coincident(SOLVED, D, s.page, IN_SPACE);
    s.parallel(drop, s.line(held(0, 0, 0), held(0, 0, 1)));
    Slvs_Entity size = Slvs_AddDistance(SOLVED, r, s.page);
    s.named["r"] = {size};
    Slvs_Entity flat = Slvs_AddPoint2D(SOLVED, o[0], o[1], s.page), side = Slvs_AddPoint2D(SOLVED, o[0] + r, o[1], s.page);
    Slvs_Coincident(SOLVED, flat, D, IN_SPACE);
    Slvs_Entity across = Slvs_AddLine2D(SOLVED, flat, side, s.page);
    Slvs_Horizontal(SOLVED, across, s.page, SLVS_E_NONE);
    Slvs_Coincident(SOLVED, side, Slvs_AddCircle(SOLVED, s.upright, flat, size, s.page), s.page);
    Slvs_Equal(SOLVED, across, drop, IN_SPACE);

    // from `middle`, `inner` along the way to O, and from there the ball's radius
    auto touch = [&](Slvs_Entity middle, Numbers m, double inner) {
        Slvs_Entity at = free((m[0] + o[0]) / 2, (m[1] + o[1]) / 2, (m[2] + o[2]) / 2);
        Slvs_Coincident(SOLVED, at, s.line(middle, O), IN_SPACE);
        s.distance(middle, at, inner);
        Slvs_Equal(SOLVED, s.line(at, O), drop, IN_SPACE);
    };
    // the cylinder, from the nearest point of its axis
    Slvs_Entity axis = s.line(held(44, -20, 28), held(44, 50, 28)), E = free(44, o[1], 28);
    Slvs_Coincident(SOLVED, E, axis, IN_SPACE);
    square(s.line(E, O), axis);
    touch(E, {44, o[1], 28}, 20);
    // the cone, along its edge from the apex to J, which stands in one upright plane with O
    Slvs_Entity apex = held(-15, 15, 40), base = held(-15, 15, 0), J = free(15, 15, 0);
    Slvs_Coincident(SOLVED, J, s.line(base, D), IN_SPACE);
    s.distance(base, J, 30);
    Slvs_Entity edge = s.line(apex, J), M = free(5, 14, 13), out = s.line(M, O);
    Slvs_Coincident(SOLVED, M, edge, IN_SPACE);
    square(out, edge);
    Slvs_Equal(SOLVED, out, drop, IN_SPACE);
    // the ring, from the nearest point of the circle through its middle
    Slvs_Entity middle = held(20, 55, 22);
    Slvs_Entity level = Slvs_AddWorkplane(GIVEN, middle, s.upright), over = free(o[0], o[1], 22);
    Slvs_Coincident(SOLVED, over, level, IN_SPACE);
    Slvs_Coincident(SOLVED, over, drop, IN_SPACE);
    Slvs_Entity W = free(20, 24, 22);
    Slvs_Coincident(SOLVED, W, s.line(middle, over), IN_SPACE);
    s.distance(middle, W, 31);
    touch(W, {20, 24, 22}, 5);
});
