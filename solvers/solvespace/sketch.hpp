// What the cases for SolveSpace share. A case is one function that draws the whole sketch with libslvs,
// the solver SolveSpace offers other programs: libslvs keeps no document, so the sketch is drawn anew for
// each frame, from where the last one left it.
#pragma once
#include <slvs.h>

#include <cmath>
#include <map>
#include <string>
#include <vector>

using Numbers = std::vector<double>;

// libslvs solves one group with every other held: what is given, and what is found
constexpr uint32_t GIVEN = 1, SOLVED = 2;
inline const Slvs_Entity IN_SPACE = SLVS_E_FREE_IN_3D;

// a rigid part: the plane z = 0 of its own frame, whose origin and normal are free
struct Part {
    Slvs_Entity origin, normal, plane;
};

struct Sketch {
    std::map<std::string, Numbers> at;       // where each named thing stands, before and after the solve
    std::map<std::string, double> sent;      // this frame's numbers
    std::map<std::string, std::vector<Slvs_Entity>> named;
    Slvs_Entity page;                        // the plane z = 0
    Slvs_Entity upright;                     // the world's own normal: z up, x to the right

    Slvs_Entity put(const std::string &name, const Numbers &p, uint32_t group) {
        Slvs_Entity e = p.size() == 2 ? Slvs_AddPoint2D(group, p[0], p[1], page)
                                      : Slvs_AddPoint3D(group, p[0], p[1], p[2]);
        named[name] = {e};
        return e;
    }
    // a point held where it stands, one held where it is put, and one the solver places
    Slvs_Entity fixed(const std::string &name) { return put(name, at.at(name), GIVEN); }
    Slvs_Entity fixed(const std::string &name, const Numbers &p) { return put(name, p, GIVEN); }
    Slvs_Entity point(const std::string &name) { return put(name, at.at(name), SOLVED); }

    Slvs_Entity line(Slvs_Entity a, Slvs_Entity b) {
        return Slvs_IsPoint2D(a) ? Slvs_AddLine2D(SOLVED, a, b, page) : Slvs_AddLine3D(SOLVED, a, b);
    }
    void distance(Slvs_Entity a, Slvs_Entity b, double d) {
        Slvs_Distance(SOLVED, a, b, d, Slvs_IsPoint2D(a) ? page : IN_SPACE);
    }

    Part part(const std::string &name) {
        const Numbers &p = at.at(name);
        Part r;
        r.origin = Slvs_AddPoint3D(SOLVED, p[0], p[1], p[2]);
        r.normal = Slvs_AddNormal3D(SOLVED, p[3], p[4], p[5], p[6]);
        r.plane = Slvs_AddWorkplane(SOLVED, r.origin, r.normal);
        named[name] = {r.origin, r.normal};
        return r;
    }
    // a point of a part, in the plane z = 0 of its frame
    Slvs_Entity on(const Part &p, double x, double y) { return Slvs_AddPoint2D(GIVEN, x, y, p.plane); }
    // the direction (x, y) of a part, as a line from its origin
    Slvs_Entity way(const Part &p, double x, double y) {
        return Slvs_AddLine2D(GIVEN, on(p, 0, 0), on(p, x, y), p.plane);
    }
    // two directions made parallel; libslvs takes a normal here as it does a line
    void parallel(Slvs_Entity a, Slvs_Entity b) {
        Slvs_AddConstraint(SOLVED, SLVS_C_PARALLEL, IN_SPACE, 0, SLVS_E_NONE, SLVS_E_NONE, a, b,
                           SLVS_E_NONE, SLVS_E_NONE, 0, 0);
    }
};

struct Implementation {
    void (*draw)(Sketch &) = nullptr;
    bool diagnoses = false;
    std::string refuses;
};
std::map<std::string, Implementation> &implementations();

struct Case {
    Case(const std::string &id, void (*draw)(Sketch &), bool diagnoses = false) {
        implementations()[id] = {draw, diagnoses, ""};
    }
};
