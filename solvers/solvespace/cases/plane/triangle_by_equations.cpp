#include "sketch.hpp"

// libslvs has no equations: the lengths of the two are laid end to end along lines, each made equal to the
// side it stands for
static Case c("plane/triangle-by-equations", [](Sketch &s) {
    auto held = [&](double x, double y) { return Slvs_AddPoint2D(GIVEN, x, y, s.page); };
    auto free = [&](double x, double y) { return Slvs_AddPoint2D(SOLVED, x, y, s.page); };
    Slvs_Entity A = s.fixed("A"), B = s.point("B"), C = s.point("C");
    Slvs_Entity x_axis = Slvs_AddLine2D(GIVEN, A, held(84, 0), s.page), y_axis = Slvs_AddLine2D(GIVEN, A, held(0, 84), s.page);
    Slvs_Entity AB = s.line(A, B), BC = s.line(B, C), CA = s.line(C, A);
    Slvs_Coincident(SOLVED, B, x_axis, s.page);
    // the perimeter: AB, then BC, then CA
    Slvs_Entity after = free(46.8, 0);
    Slvs_Coincident(SOLVED, after, x_axis, s.page);
    Slvs_Equal(SOLVED, s.line(B, after), BC, s.page);
    Slvs_Equal(SOLVED, s.line(after, held(84, 0)), CA, s.page);
    // BC is twice CA, less 22
    Slvs_Entity twice = free(0, 47.7);
    Slvs_Coincident(SOLVED, twice, y_axis, s.page);
    Slvs_Entity double_CA = s.line(A, twice);
    Slvs_Ratio(SOLVED, double_CA, CA, 2, s.page);
    Slvs_LengthDiff(SOLVED, double_CA, BC, 22, s.page);
    // the height is AB less 4
    Slvs_Entity foot = free(13, 0);
    Slvs_Coincident(SOLVED, foot, x_axis, s.page);
    Slvs_Entity height = s.line(foot, C);
    Slvs_Vertical(SOLVED, height, s.page, SLVS_E_NONE);
    Slvs_LengthDiff(SOLVED, AB, height, 4, s.page);
});
