#include "sketch.hpp"

static Case c("plane/pappus-counted", [](Sketch &s) {
    std::map<char, Slvs_Entity> p = {{'A', s.fixed("A")}, {'B', s.fixed("B")}};
    for (char n : std::string("CDEFXYZ")) p[n] = s.point(std::string(1, n));
    for (const char *on : {"CAB", "FDE", "XAE", "XDB", "YAF", "YDC", "ZBF", "ZEC", "ZXY"})
        Slvs_Coincident(SOLVED, p[on[0]], s.line(p[on[1]], p[on[2]]), s.page);
}, true);
