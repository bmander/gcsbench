#include "sketch.hpp"

static Case c("space/prism-with-struts-at-their-longest", [](Sketch &s) {
    std::vector<Slvs_Entity> A, B;
    for (std::string i : {"0", "1", "2"}) {
        A.push_back(s.fixed("A" + i));
        B.push_back(s.point("B" + i));
    }
    for (int i = 0; i < 3; i++) {
        s.distance(B[i], B[(i + 1) % 3], 30 * sqrt(3));
        s.distance(A[i], B[(i + 2) % 3], 50);
        s.distance(A[i], B[i], sqrt(2500 + 1800 * sqrt(3)));
    }
});
