import math
import unittest

import caladan as cal


class StructureTests(unittest.TestCase):
    def setUp(self):
        self.host = cal.Material(name="host", n=2.0)
        self.air = cal.Material("air", 1.0)
        self.period = 400e-9
        self.lattice = cal.Lattice.square(period=self.period)

    def patterned(self, x=0.0):
        hole = cal.Circle(self.period / 4, self.air, center=(x, 0))
        return cal.Layer(self.host, 100e-9, pattern=hole, active=True)

    def test_uniform_complex_layer(self):
        mat = cal.Material("film", 2 + 0.1j)
        s = cal.Structure(self.lattice, [cal.Layer(mat, 10e-9)])
        self.assertEqual(s.epsilon_fourier(0, 0, 0), (2 + 0.1j) ** 2)
        self.assertEqual(s.epsilon_fourier(0, 1, 0), 0)
        with self.assertRaises(IndexError):
            s.epsilon_fourier(1, 0, 0)

    def test_circle_average_and_translation(self):
        s = cal.Structure(
            self.lattice, [self.patterned(), self.patterned(self.period / 4)]
        )
        self.assertAlmostEqual(s.epsilon_fourier(0, 0, 0), 4 - 3 * math.pi / 16)
        # At radius a/4, J1(pi/2) = 0.5668240889058739.
        first = -0.75 * 0.5668240889058739
        self.assertAlmostEqual(s.epsilon_fourier(0, 1, 0), first, places=13)
        self.assertAlmostEqual(s.epsilon_fourier(1, 1, 0), -1j * first, places=13)
        self.assertAlmostEqual(s.epsilon_fourier(1, -1, 0), 1j * first, places=13)

    def test_structure_owns_snapshot(self):
        layers = [self.patterned()]
        s = cal.Structure(self.lattice, layers)
        layers.clear()
        self.assertTrue(s.layers[0].active)
        self.assertEqual(s.layers[0].pattern.material.name, "air")
        with self.assertRaises(AttributeError):
            s.layers[0].thickness = 1

    def test_invalid_geometry(self):
        with self.assertRaises(ValueError):
            cal.Lattice((1, 2), (2, 4))
        with self.assertRaises(ValueError):
            cal.Layer(self.host, math.nan)
        with self.assertRaises(ValueError):
            cal.Material("invalid", complex(1, math.inf))
        with self.assertRaises(ValueError):
            cal.Structure(self.lattice, [])
        with self.assertRaisesRegex(ValueError, "overlap"):
            cal.Structure(cal.Lattice((1e-6, 0), (2e-6, 1e-7)), [self.patterned()])
