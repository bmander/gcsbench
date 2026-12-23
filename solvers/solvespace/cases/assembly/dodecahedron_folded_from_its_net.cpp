#include "sketch.hpp"

// the edges that meet, a hinge and the rest alike: each is the two corners at its ends
static const int MEET[30][4] = {
    {0, 0, 1, 0}, {0, 1, 2, 0}, {0, 2, 3, 0}, {0, 3, 4, 0}, {0, 4, 5, 0}, {1, 2, 6, 0}, {6, 3, 7, 0},
    {7, 1, 8, 0}, {7, 2, 9, 0}, {7, 3, 10, 0}, {7, 4, 11, 0}, {1, 4, 2, 1}, {1, 1, 5, 4}, {1, 3, 11, 3},
    {2, 4, 3, 1}, {2, 3, 10, 3}, {2, 2, 11, 2}, {3, 4, 4, 1}, {3, 3, 9, 3}, {3, 2, 10, 2}, {4, 4, 5, 1},
    {4, 3, 8, 3}, {4, 2, 9, 2}, {5, 3, 6, 1}, {5, 2, 8, 2}, {6, 2, 8, 1}, {6, 4, 11, 4}, {8, 4, 9, 1},
    {9, 4, 10, 1}, {10, 4, 11, 1}};

static Case c("assembly/dodecahedron-folded-from-its-net", [](Sketch &s) {
    std::vector<Part> f;
    for (int k = 0; k < 12; k++) f.push_back(s.part("f" + std::to_string(k)));
    Slvs_Coincident(SOLVED, f[0].origin, Slvs_AddPoint3D(GIVEN, 0, 0, 0), IN_SPACE);
    Slvs_SameOrientation(SOLVED, f[0].normal, Slvs_AddNormal3D(GIVEN, 1, 0, 0, 0));
    auto corner = [&](int face, int k) {
        double turn = (72 * (k % 5) - 36) * M_PI / 180, out = 10 / sin(M_PI / 5);
        return s.on(f[face], out * cos(turn), out * sin(turn));
    };
    for (auto [a, i, b, j] : MEET) {
        Slvs_Coincident(SOLVED, corner(a, i), corner(b, j + 1), IN_SPACE);
        Slvs_Coincident(SOLVED, corner(a, i + 1), corner(b, j), IN_SPACE);
    }
});
