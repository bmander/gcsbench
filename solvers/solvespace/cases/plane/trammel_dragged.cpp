#include "sketch.hpp"

// as SolveSpace's own window drags a point: it starts under the pointer, and is moved as little as may be
static Case c("plane/trammel-dragged", [](Sketch &s) {
    s.at["T"] = {s.sent["px"], s.sent["py"]};
    Slvs_Entity O = s.fixed("O"), U = s.point("U"), V = s.point("V"), T = s.point("T");
    Slvs_Horizontal(SOLVED, O, s.page, U);
    Slvs_Vertical(SOLVED, O, s.page, V);
    // the bar from end to end, and the other slider on it
    s.distance(V, T, 35);
    Slvs_Coincident(SOLVED, U, s.line(V, T), s.page);
    s.distance(U, T, 15);
    Slvs_MarkDragged(T);
});
