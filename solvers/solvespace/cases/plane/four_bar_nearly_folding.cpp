#include "sketch.hpp"

// SolveSpace holds an angle by its cosine, which cannot tell t from -t: the crank's pin is put in place
static Case c("plane/four-bar-nearly-folding", [](Sketch &s) {
    double t = s.sent["t"];
    Slvs_Entity D = s.fixed("D"), B = s.fixed("B", {10 * cos(t), 10 * sin(t)}), C = s.point("C");
    s.fixed("A");
    s.distance(B, C, 35);
    s.distance(D, C, 15.005);
});
