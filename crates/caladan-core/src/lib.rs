//! Periodic optical structures. Lengths are in metres.
pub use num_complex::Complex64;
use std::f64::consts::{PI, TAU};

pub type Vector = (f64, f64);
type Result<T> = std::result::Result<T, &'static str>;

fn positive(x: f64) -> bool {
    x.is_finite() && x > 0.0
}

#[derive(Clone, Debug)]
pub struct Material {
    pub name: String,
    pub n: Complex64,
}

impl Material {
    pub fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty() || !self.n.is_finite() {
            return Err("material requires a nonempty name and finite refractive index");
        }
        Ok(())
    }

    /// Relative permittivity for a nonmagnetic material.
    pub fn epsilon(&self) -> Complex64 {
        self.n * self.n
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lattice {
    pub a1: Vector,
    pub a2: Vector,
}

impl Lattice {
    pub fn new(a1: Vector, a2: Vector) -> Result<Self> {
        let lattice = Self { a1, a2 };
        if !positive(lattice.area()) {
            return Err("primitive vectors must span a finite nonzero area");
        }
        Ok(lattice)
    }

    pub fn rectangular(a: f64, b: f64) -> Result<Self> {
        if !positive(a) || !positive(b) {
            return Err("periods must be positive and finite");
        }
        Self::new((a, 0.), (0., b))
    }

    pub fn square(period: f64) -> Result<Self> {
        Self::rectangular(period, period)
    }

    pub fn triangular(period: f64) -> Result<Self> {
        if !positive(period) {
            return Err("period must be positive and finite");
        }
        Self::new((period, 0.), (period / 2., period * 3_f64.sqrt() / 2.))
    }

    fn det(self) -> f64 {
        self.a1.0 * self.a2.1 - self.a1.1 * self.a2.0
    }
    pub fn area(self) -> f64 {
        self.det().abs()
    }

    /// Reciprocal basis in radians per metre, a_i dot b_j = 2π δ_ij.
    pub fn reciprocal(self) -> (Vector, Vector) {
        let k = TAU / self.det();
        (
            (k * self.a2.1, -k * self.a2.0),
            (-k * self.a1.1, k * self.a1.0),
        )
    }

    // Gauss reduction finds the nearest periodic copy even for a skew basis.
    fn shortest_period(self) -> f64 {
        let (mut u, mut v) = (self.a1, self.a2);
        loop {
            if v.0.hypot(v.1) < u.0.hypot(u.1) {
                std::mem::swap(&mut u, &mut v);
            }
            let length = u.0.hypot(u.1);
            let projection = (v.0 * (u.0 / length) + v.1 * (u.1 / length)) / length;
            if !projection.is_finite() {
                return 0.;
            }
            if projection.abs() <= 0.5 {
                return length;
            }
            let q = projection.round();
            let reduced = (v.0 - q * u.0, v.1 - q * u.1);
            if reduced.0.hypot(reduced.1) >= length {
                return length;
            }
            v = reduced;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Circle {
    pub radius: f64,
    pub material: Material,
    pub center: Vector,
}

impl Circle {
    pub fn validate(&self) -> Result<()> {
        if !positive(self.radius) || !self.center.0.is_finite() || !self.center.1.is_finite() {
            return Err("circle requires a positive finite radius and finite center");
        }
        self.material.validate()
    }
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub material: Material,
    pub thickness: f64,
    pub pattern: Option<Circle>,
    pub active: bool,
}

impl Layer {
    pub fn validate(&self) -> Result<()> {
        if !positive(self.thickness) {
            return Err("thickness must be positive and finite");
        }
        self.material.validate()?;
        if let Some(circle) = &self.pattern {
            circle.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Structure {
    lattice: Lattice,
    layers: Vec<Layer>,
}

impl Structure {
    pub fn new(lattice: Lattice, layers: Vec<Layer>) -> Result<Self> {
        Lattice::new(lattice.a1, lattice.a2)?;
        if layers.is_empty() {
            return Err("at least one layer is required");
        }
        let spacing = lattice.shortest_period();
        for layer in &layers {
            layer.validate()?;
            if let Some(circle) = &layer.pattern
                && 2. * circle.radius > spacing
            {
                return Err("circle overlaps a periodic copy");
            }
        }
        Ok(Self { lattice, layers })
    }

    pub fn lattice(&self) -> Lattice {
        self.lattice
    }
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// Cell average of ε(r) exp(-i G·r), with G = m b1 + n b2.
    pub fn epsilon_fourier(&self, layer: usize, m: i32, n: i32) -> Option<Complex64> {
        let layer = self.layers.get(layer)?;
        let background = layer.material.epsilon();
        let dc = m == 0 && n == 0;
        let mut value = if dc { background } else { Complex64::ZERO };
        if let Some(circle) = &layer.pattern {
            let (b1, b2) = self.lattice.reciprocal();
            let (m, n) = (f64::from(m), f64::from(n));
            let (gx, gy) = (m * b1.0 + n * b2.0, m * b1.1 + n * b2.1);
            let x = circle.radius * gx.hypot(gy);
            let form = if x == 0. { 1. } else { 2. * libm::j1(x) / x };
            let fill = PI * circle.radius.powi(2) / self.lattice.area();
            let phase = -(gx * circle.center.0 + gy * circle.center.1);
            value += (circle.material.epsilon() - background)
                * Complex64::from_polar(fill * form, phase);
        }
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reciprocal_basis_is_dual_for_either_orientation() {
        for lattice in [
            Lattice::triangular(3e-7).unwrap(),
            Lattice::new((1., 2.), (2., 1.)).unwrap(),
        ] {
            let (b1, b2) = lattice.reciprocal();
            for (a, b, expected) in [
                (lattice.a1, b1, TAU),
                (lattice.a2, b2, TAU),
                (lattice.a1, b2, 0.),
                (lattice.a2, b1, 0.),
            ] {
                assert!((a.0 * b.0 + a.1 * b.1 - expected).abs() < 1e-14);
            }
        }
    }

    #[test]
    fn closest_copy_can_be_several_cells_away() {
        let lattice = Lattice::new((1., 0.), (5., 0.25)).unwrap();
        assert_eq!(lattice.shortest_period(), 0.25);
    }
}
