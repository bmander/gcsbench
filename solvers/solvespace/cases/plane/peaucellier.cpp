#include "sketch.hpp"

// SolveSpace holds an angle by its cosine, which cannot tell t from -t: the crank's pin is put in place
static Case c("plane/peaucellier", [](Sketch &s) {
    double t = s.sent["t"];
    s.fixed("M");
    Slvs_Entity O = s.fixed("O"), P = s.fixed("P", {16 + 16 * cos(t), 16 * sin(t)});
    Slvs_Entity Q = s.point("Q"), E = s.point("E"), F = s.point("F");
    s.distance(O, E, 50);
    s.distance(O, F, 50);
    s.distance(P, E, 20);
    s.distance(P, F, 20);
    s.distance(Q, E, 20);
    s.distance(Q, F, 20);
});
