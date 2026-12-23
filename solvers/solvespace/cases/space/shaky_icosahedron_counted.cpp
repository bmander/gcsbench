#include "sketch.hpp"

static Case c("space/shaky-icosahedron-counted", [](Sketch &s) {
    std::map<char, Slvs_Entity> p;
    for (char n = 'A'; n <= 'L'; n++) p[n] = s.point(std::string(1, n));
    for (std::string e : {"AC", "BD", "EG", "FH", "IK", "JL"}) s.distance(p[e[0]], p[e[1]], 40);
    for (std::string e : {"AE", "AF", "AI", "AK", "BG", "BH", "BI", "BK", "CE", "CF", "CJ", "CL",
                          "DG", "DH", "DJ", "DL", "EI", "EJ", "FK", "FL", "GI", "GJ", "HK", "HL"})
        s.distance(p[e[0]], p[e[1]], 10 * sqrt(6));
}, true);
