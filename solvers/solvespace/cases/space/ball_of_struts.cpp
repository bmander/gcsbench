#include "sketch.hpp"

// the corners each middle is between: P12 first
static const int EDGES[30][2] = {
    {0, 2}, {0, 4}, {0, 6}, {0, 8}, {0, 9}, {1, 3}, {1, 4}, {1, 6}, {1, 10}, {1, 11}, {2, 5}, {2, 7},
    {2, 8}, {2, 9}, {3, 5}, {3, 7}, {3, 10}, {3, 11}, {4, 6}, {4, 8}, {4, 10}, {5, 7}, {5, 8}, {5, 10},
    {6, 9}, {6, 11}, {7, 9}, {7, 11}, {8, 10}, {9, 11},
};

static Case c("space/ball-of-struts", [](Sketch &s) {
    std::vector<Slvs_Entity> P;
    auto held = [](int p) { return p == 12 || p == 15 || p == 24; };
    for (int i = 0; i < 42; i++) {
        std::string name = "P" + std::to_string(i);
        P.push_back(held(i) ? s.fixed(name) : s.point(name));
    }
    std::map<std::pair<int, int>, int> middle;
    for (int i = 0; i < 30; i++) {
        middle[{EDGES[i][0], EDGES[i][1]}] = 12 + i;
        for (int corner : EDGES[i]) s.distance(P[corner], P[12 + i], 50 * sqrt(2 - sqrt(2 + 2 / sqrt(5))));
    }
    auto between = [&](int p, int q) {
        if (!held(p) || !held(q)) s.distance(P[p], P[q], 100 / (1 + sqrt(5)));
    };
    // round each face, whose three edges are all there
    for (int a = 0; a < 12; a++)
        for (int b = a + 1; b < 12; b++)
            for (int c = b + 1; c < 12; c++)
                if (middle.count({a, b}) && middle.count({b, c}) && middle.count({a, c})) {
                    between(middle[{a, b}], middle[{b, c}]);
                    between(middle[{b, c}], middle[{a, c}]);
                    between(middle[{a, c}], middle[{a, b}]);
                }
});
