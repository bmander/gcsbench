#include "sketch.hpp"

static Case c("plane/turning-squares", [](Sketch &s) {
    std::vector<Slvs_Entity> A = {s.fixed("A0")}, B;
    for (int i = 1; i < 110; i++) A.push_back(s.point("A" + std::to_string(i)));
    for (int i = 0; i < 110; i++) B.push_back(s.point("B" + std::to_string(i)));
    Slvs_Horizontal(SOLVED, s.line(A[0], A[2]), s.page, SLVS_E_NONE);
    s.distance(A[0], A[2], s.sent["w"]);
    for (int r = 0; r < 10; r++) {
        for (int c = 0; c < 10; c++) {
            Slvs_Entity left = A[11 * r + c], top = B[10 * r + c + 10], right = A[11 * r + c + 1], bottom = B[10 * r + c];
            s.distance(left, top, 10);
            s.distance(top, right, 10);
            s.distance(right, bottom, 10);
            s.distance(bottom, left, 10);
            s.distance(left, right, sqrt(200));
        }
    }
});
