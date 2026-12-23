#include "sketch.hpp"

static Case c("space/tripod-nearly-flat", [](Sketch &s) {
    Slvs_Entity P = s.point("P");
    s.distance(s.fixed("A"), P, s.sent["l1"]);
    s.distance(s.fixed("B"), P, s.sent["l2"]);
    s.distance(s.fixed("C"), P, s.sent["l3"]);
});
