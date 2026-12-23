#include "sketch.hpp"

// as SolveSpace's own window drags a point: it starts under the pointer, and is moved as little as may be
static Case c("plane/arm-stretched-dragged", [](Sketch &s) {
    s.at["T"] = {s.sent["px"], s.sent["py"]};
    Slvs_Entity O = s.fixed("O"), E = s.point("E"), T = s.point("T");
    s.distance(O, E, 30);
    s.distance(E, T, 20);
    Slvs_MarkDragged(T);
});
