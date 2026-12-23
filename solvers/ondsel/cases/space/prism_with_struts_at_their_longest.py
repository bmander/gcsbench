from math import sqrt


def mechanism(m, numbers):
    A, B = ([m.point(f"{row}{i}") for i in range(3)] for row in "AB")
    for i in range(3):
        m.joint("fixed", m.mark(None, m.at[f"A{i}"]), m.mark(A[i]))
    for i in range(3):
        m.distance(m.mark(B[i]), m.mark(B[(i + 1) % 3]), 30 * sqrt(3))
        m.distance(m.mark(A[i]), m.mark(B[(i + 2) % 3]), 50)
        m.distance(m.mark(A[i]), m.mark(B[i]), sqrt(2500 + 1800 * sqrt(3)))
