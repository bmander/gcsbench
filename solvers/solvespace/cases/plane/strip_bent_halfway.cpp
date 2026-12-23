#include "sketch.hpp"

static Case c("plane/strip-bent-halfway", [](Sketch &s) {
    Slvs_Entity start = Slvs_AddPoint2D(GIVEN, 0, 0, s.page);
    Slvs_Entity O = s.point("O"), B = s.point("B"), C = s.fixed("C", {s.sent["cx"], s.sent["cy"]});
    Slvs_Entity bent = Slvs_AddArc(SOLVED, s.upright, O, start, B, s.page), flat = s.line(B, C);
    Slvs_Vertical(SOLVED, s.line(start, O), s.page, SLVS_E_NONE);
    Slvs_Tangent(SOLVED, bent, flat, s.page);
    Slvs_Equal(SOLVED, flat, bent, s.page);
});
