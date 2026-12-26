"""Check the negative Fourier phase of a quarter-period translation.

On a square lattice, G = (2*pi/a)*(m, n). Translating the hole by a/4
along x multiplies its harmonic by exp(-i*pi*m/2). Only the phase
changes; the cell average and the y harmonic stay fixed.
"""

import cmath

import caladan as cal

period = 400e-9
host = cal.Material("host", 2.0)
air = cal.Material("air", 1.0)
lattice = cal.Lattice.square(period=period)


def structure_at(x):
    hole = cal.Circle(radius=period / 4, material=air, center=(x, 0.0))
    slab = cal.Layer(host, 100e-9, pattern=hole)
    return cal.Structure(lattice, [slab])


centered = structure_at(0.0)
shifted = structure_at(period / 4)
print("m n  centered coefficient  shifted coefficient")
for m, n, factor in [(0, 0, 1), (1, 0, -1j), (0, 1, 1)]:
    before = centered.epsilon_fourier(0, m, n)
    after = shifted.epsilon_fourier(0, m, n)
    print(f"{m} {n}  {before:.12g}  {after:.12g}")
    if not cmath.isclose(after, factor * before, rel_tol=1e-12, abs_tol=1e-12):
        raise ValueError(f"Unexpected phase for ({m}, {n}): {after}")

print("The (1, 0) harmonic acquires -i; the other two are unchanged.")
