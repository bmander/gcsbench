#include "sketch.hpp"

// A circular pattern of six: each tip is as far from the one before it as from the center. The first starts
// under the pointer, and is moved as little as may be.
static Case c("plane/saw-blade-dragged", [](Sketch &s) {
    s.at["T0"] = {s.sent["px"], s.sent["py"]};
    Slvs_Entity O = Slvs_AddPoint2D(GIVEN, 0, 0, s.page);
    std::vector<Slvs_Entity> T, N;
    for (int i = 0; i < 6; i++) T.push_back(s.point("T" + std::to_string(i)));
    for (int i = 0; i < 6; i++) N.push_back(s.point("N" + std::to_string(i)));
    for (int i = 0; i < 5; i++) {
        Slvs_Entity radius = s.line(O, T[i]);
        Slvs_Equal(SOLVED, radius, s.line(O, T[i + 1]), s.page);
        Slvs_Equal(SOLVED, radius, s.line(T[i], T[i + 1]), s.page);
    }
    for (int i = 0; i < 6; i++) {
        s.distance(N[i], T[i], 18);
        s.distance(N[i], T[(i + 1) % 6], 30);
    }
    Slvs_MarkDragged(T[0]);
});
