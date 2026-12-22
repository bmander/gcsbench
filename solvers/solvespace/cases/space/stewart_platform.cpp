#include "sketch.hpp"

static Case c("space/stewart-platform", [](Sketch &s) {
    Slvs_Entity A = s.fixed("A"), B = s.fixed("B"), C = s.fixed("C");
    Slvs_Entity P = s.point("P"), Q = s.point("Q"), R = s.point("R");
    s.distance(P, Q, 6 * sqrt(3));
    s.distance(Q, R, 6 * sqrt(3));
    s.distance(R, P, 6 * sqrt(3));
    s.distance(A, P, s.sent["l1"]);
    s.distance(B, P, s.sent["l2"]);
    s.distance(B, Q, s.sent["l3"]);
    s.distance(C, Q, s.sent["l4"]);
    s.distance(C, R, s.sent["l5"]);
    s.distance(A, R, s.sent["l6"]);
});
