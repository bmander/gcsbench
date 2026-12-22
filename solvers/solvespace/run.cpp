// The gcsbench runner for SolveSpace's solver.
//
//     solvers/solvespace/bin/run CASE        a session over standard input and output (SPEC.md)
//     solvers/solvespace/bin/run --version
#include "sketch.hpp"

#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <iostream>

std::map<std::string, Implementation> &implementations() {
    static std::map<std::string, Implementation> all;
    return all;
}

// The harness's messages are objects of objects of numbers or lists of numbers: every number, under the
// last name before it. `"frame"`, a number of the message itself, is read and left.
static std::map<std::string, Numbers> read(const std::string &text) {
    std::map<std::string, Numbers> out;
    std::string name;
    for (size_t i = 0; i < text.size();) {
        char c = text[i];
        if (c == '"') {
            size_t end = text.find('"', i + 1);
            name = text.substr(i + 1, end - i - 1);
            i = end + 1;
        } else if (c == '-' || (c >= '0' && c <= '9')) {
            char *end;
            out[name].push_back(std::strtod(&text[i], &end));
            i = end - text.data();
        } else {
            i++;
        }
    }
    return out;
}

static std::string written(const std::map<std::string, Numbers> &at) {
    std::string out = "{";
    char number[40];
    for (auto &[name, values] : at) {
        out += (out.size() > 1 ? ",\"" : "\"") + name + "\":[";
        for (size_t i = 0; i < values.size(); i++) {
            std::snprintf(number, sizeof number, "%s%.17g", i ? "," : "", values[i]);
            out += number;
        }
        out += "]";
    }
    return out + "}";
}

static const char *RESULTS[] = {"okay", "inconsistent", "didn't converge", "too many unknowns",
                                "redundant, okay"};

int main(int argc, char **argv) {
    std::string asked = argc > 1 ? argv[1] : "";
    if (asked == "--version") {
        std::cout << "SolveSpace, libslvs at " COMMIT "\n";
        return 0;
    }
    auto found = implementations().find(asked);
    if (found == implementations().end()) {
        std::cerr << "no implementation of " << asked << "\n";
        return 2;
    }
    std::cout << "{\"status\":\"ready\"}" << std::endl;
    std::string line;
    std::getline(std::cin, line);
    Sketch sketch;
    sketch.at = read(line);

    while (std::getline(std::cin, line)) {
        for (auto &[name, value] : read(line)) sketch.sent[name] = value[0];
        auto began = std::chrono::steady_clock::now();
        Slvs_ClearSketch();
        sketch.named.clear();
        sketch.page = Slvs_AddBase2D(GIVEN);
        sketch.upright = Slvs_AddNormal3D(GIVEN, 1, 0, 0, 0);
        found->second.draw(sketch);
        Slvs_SolveResult r = Slvs_SolveSketch(SOLVED, nullptr);
        bool solved = r.result == SLVS_RESULT_OKAY || r.result == SLVS_RESULT_REDUNDANT_OKAY;
        if (solved) {
            for (auto &[name, entities] : sketch.named) {
                Numbers values;
                for (auto &e : entities)
                    for (Slvs_hParam p : e.param)
                        if (p) values.push_back(Slvs_GetParamValue(p));
                sketch.at[name] = values;
            }
        }
        std::chrono::duration<double> took = std::chrono::steady_clock::now() - began;
        std::cout << "{\"seconds\":" << took.count() << ",";
        if (found->second.diagnoses && r.result != SLVS_RESULT_DIDNT_CONVERGE)
            std::cout << "\"status\":\"ok\",\"freedoms\":" << r.dof
                      << ",\"redundant\":" << (r.result == SLVS_RESULT_REDUNDANT_OKAY ? "true" : "false")
                      << ",\"conflict\":" << (r.result == SLVS_RESULT_INCONSISTENT ? "true" : "false");
        else if (solved)
            std::cout << "\"status\":\"ok\",\"at\":" << written(sketch.at);
        else
            std::cout << "\"status\":\"unsolved\",\"reason\":\"" << RESULTS[r.result] << "\"";
        std::cout << "}" << std::endl;
    }
}
