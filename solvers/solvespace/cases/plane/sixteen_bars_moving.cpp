#include "sketch.hpp"

static Case c("plane/sixteen-bars-moving", [](Sketch &s) {
    const int squares[4][4] = {
        {881, 3281, 6161, 3761}, {3281, 881, 3761, 6161}, {6161, 3761, 881, 3281}, {3761, 6161, 3281, 881}};
    std::vector<Slvs_Entity> A = {s.fixed("A0")}, B;
    for (int i = 1; i < 4; i++) A.push_back(s.point("A" + std::to_string(i)));
    for (int i = 0; i < 4; i++) B.push_back(s.point("B" + std::to_string(i)));
    Slvs_Horizontal(SOLVED, s.line(A[0], A[1]), s.page, SLVS_E_NONE);
    s.distance(A[0], A[1], s.sent["w"]);
    for (int i = 0; i < 4; i++)
        for (int j = 0; j < 4; j++) s.distance(A[i], B[j], std::sqrt(squares[i][j]));
});
