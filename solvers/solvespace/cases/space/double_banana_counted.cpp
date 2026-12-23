#include "sketch.hpp"

static Case c("space/double-banana-counted", [](Sketch &s) {
    std::map<char, Slvs_Entity> p;
    for (char n : std::string("HKABCDEF")) p[n] = s.point(std::string(1, n));
    auto banana = [&](char a, char b, char c, double ab, double bc) {
        s.distance(p[a], p[b], ab);
        s.distance(p[b], p[c], bc);
        s.distance(p[c], p[a], bc);
        for (char end : {'H', 'K'}) {
            s.distance(p[end], p[a], 13);
            s.distance(p[end], p[b], 13);
            s.distance(p[end], p[c], 15);
        }
    };
    banana('A', 'B', 'C', 8, 2 * std::sqrt(13));
    banana('D', 'E', 'F', 6, std::sqrt(34));
}, true);
