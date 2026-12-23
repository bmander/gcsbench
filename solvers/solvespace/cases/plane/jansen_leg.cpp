#include "sketch.hpp"

// SolveSpace holds an angle by its cosine, which cannot tell t from -t: the crank's pin is put in place
static Case c("plane/jansen-leg", [](Sketch &s) {
    double t = s.sent["t"];
    s.fixed("O");
    Slvs_Entity B = s.fixed("B"), A = s.fixed("A", {15 * cos(t), 15 * sin(t)});
    Slvs_Entity C = s.point("C"), D = s.point("D"), E = s.point("E"), F = s.point("F"), G = s.point("G");
    s.distance(B, C, 41.5);
    s.distance(A, C, 50);
    s.distance(A, D, 61.9);
    s.distance(B, D, 39.3);
    s.distance(B, E, 40.1);
    s.distance(C, E, 55.8);
    s.distance(D, F, 36.7);
    s.distance(E, F, 39.4);
    s.distance(D, G, 49);
    s.distance(F, G, 65.7);
});
