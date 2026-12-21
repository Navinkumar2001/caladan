import math
import unittest

from scipy.integrate import quad

import caladan as cal


class ModeTests(unittest.TestCase):
    def setUp(self):
        self.air = cal.Material("air", 1)
        self.core = cal.Material("core", 2)
        self.lattice = cal.Lattice.square(295e-9)
        self.width = 1e-6
        self.wavelength = 1.55e-6

    def test_multimode_slab_selects_fundamental(self):
        slab = cal.Structure(
            self.lattice,
            [cal.Layer(self.core, self.width)],
            lower=self.air,
            upper=self.air,
        )
        mode = cal.solve_te(slab, self.wavelength)
        k = math.tau / self.wavelength
        h = math.sqrt(4 * k * k - mode.beta**2)
        decay = math.sqrt(mode.beta**2 - k * k)
        # Even slab dispersion, first branch only.
        self.assertLess(h * self.width / 2, math.pi / 2)
        self.assertAlmostEqual(h * math.tan(h * self.width / 2) / decay, 1, delta=1e-11)

    def test_liang_profile(self):
        a = 295e-9
        host = cal.Material("GaAs", 3.57)
        clad = cal.Material("AlGaAs", 3.32)
        hole = cal.Circle(a * math.sqrt(0.16 / math.pi), self.air)
        layers = [
            cal.Layer(host, 0.2 * a),
            cal.Layer(host, 0.4 * a, pattern=hole),
            cal.Layer(cal.Material("active", math.sqrt(12.8603)), 0.3 * a, active=True),
        ]
        guide = cal.Structure(self.lattice, layers, lower=clad, upper=clad)
        # Independent transfer-matrix Bragg root, rounded to ten decimals.
        mode = cal.solve_te(guide, a / 0.2969443003)
        self.assertAlmostEqual(mode.beta * a / math.tau, 1, delta=3e-10)

        # Work in periods so quadrature resolves the submicron tails.
        def field(x):
            return math.sqrt(a) * mode.field(x * a)

        edges = [0, 0.2, 0.6, 0.9]
        power = quad(
            lambda x: field(x) ** 2, -math.inf, math.inf, epsabs=1e-11, epsrel=1e-11
        )[0]
        self.assertAlmostEqual(power, 1, delta=1e-9)
        self.assertGreater(field(0), field(-1))
        self.assertGreater(field(0.9), field(1.9))
        for x in edges:
            # Extrapolate independently from each side of the interface.
            def limits(h, x=x):
                f, g, r = (field(x + j * h) for j in (1, 2, 3))
                return 3 * f - 3 * g + r, (-5 * f + 8 * g - 3 * r) / (2 * h)

            for h in (1e-3, 5e-4, 2.5e-4):
                left, dl = limits(-h)
                right, dr = limits(h)
                self.assertLess(abs(left - right), 100 * h**3)
                self.assertLess(abs(dl - dr), 200 * h**2)

    def test_below_asymmetric_cutoff_and_invalid_inputs(self):
        substrate = cal.Material("substrate", 1.9)
        film = cal.Layer(self.core, 10e-9)
        guide = cal.Structure(self.lattice, [film], lower=substrate, upper=self.air)
        with self.assertRaisesRegex(ValueError, "no bound"):
            cal.solve_te(guide, self.wavelength)
        with self.assertRaisesRegex(ValueError, "wavelength"):
            cal.solve_te(guide, 0)
        with self.assertRaisesRegex(ValueError, "lower"):
            cal.solve_te(cal.Structure(self.lattice, [film]), self.wavelength)
        lossy = cal.Material("lossy", 1 + 0.1j)
        with self.assertRaisesRegex(ValueError, "real"):
            cal.solve_te(
                cal.Structure(self.lattice, [film], lower=lossy, upper=self.air),
                self.wavelength,
            )
