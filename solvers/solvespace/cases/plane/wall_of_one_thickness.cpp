#include "sketch.hpp"

static Case c("plane/wall-of-one-thickness", [](Sketch &s) {
    const Numbers OUTSIDE[] = {{0, 0}, {90, 0}, {114, 32}, {70, 32}, {46, 64}, {24, 64}, {0, 40}};
    std::vector<Slvs_Entity> P, Q;
    for (auto &p : OUTSIDE) P.push_back(Slvs_AddPoint2D(GIVEN, p[0], p[1], s.page));
    for (int i = 0; i < 7; i++) Q.push_back(s.point("Q" + std::to_string(i)));
    Slvs_Entity bottom = s.line(P[0], P[1]), above = s.line(Q[4], Q[5]), left = s.line(Q[6], Q[0]);
    // every inner run is parallel to its side, and as far from it as the first (Slvs_EqualPointToLine hands
    // its points and lines on in another order than this constraint takes them in)
    for (auto [a, b] : {std::pair{0, 1}, {1, 2}, {2, 3}, {3, 4}, {4, 5}, {6, 0}}) {
        Slvs_Entity side = s.line(P[a], P[b]);
        Slvs_Parallel(SOLVED, s.line(Q[a], Q[b]), side, s.page);
        if (a) Slvs_AddConstraint(SOLVED, SLVS_C_EQ_PT_LN_DISTANCES, s.page, 0, Q[0], Q[a == 6 ? 0 : a], bottom, side,
                                  SLVS_E_NONE, SLVS_E_NONE, 0, 0);
    }
    Slvs_Entity O = Slvs_AddPoint2D(GIVEN, 24, 40, s.page);
    Slvs_Entity corner = Slvs_AddArc(SOLVED, s.upright, O, Q[5], Q[6], s.page);
    Slvs_Tangent(SOLVED, corner, above, s.page);
    Slvs_Tangent(SOLVED, corner, left, s.page);
    s.distance(Q[0], Q[1], s.sent["inside"]);
});
