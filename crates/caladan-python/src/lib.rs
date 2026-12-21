use caladan_core as corelib;
use corelib::{Complex64, Vector};
use pyo3::{
    exceptions::{PyIndexError, PyValueError},
    prelude::*,
};

/// Named, constant refractive index (real or complex).
#[pyclass(frozen, module = "caladan")]
struct Material(corelib::Material);
#[pymethods]
impl Material {
    #[new]
    fn new(name: String, n: Complex64) -> PyResult<Self> {
        let mat = corelib::Material { name, n };
        mat.validate().map_err(PyValueError::new_err)?;
        Ok(Self(mat))
    }
    #[getter]
    fn name(&self) -> &str {
        &self.0.name
    }
    #[getter]
    fn n(&self) -> Complex64 {
        self.0.n
    }
    #[getter]
    fn epsilon(&self) -> Complex64 {
        self.0.epsilon()
    }
}

/// Primitive lattice vectors in metres.
#[pyclass(frozen, module = "caladan")]
struct Lattice(corelib::Lattice);
#[pymethods]
impl Lattice {
    #[new]
    fn new(a1: Vector, a2: Vector) -> PyResult<Self> {
        corelib::Lattice::new(a1, a2)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    #[staticmethod]
    fn square(period: f64) -> PyResult<Self> {
        corelib::Lattice::square(period)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    #[staticmethod]
    fn rectangular(a: f64, b: f64) -> PyResult<Self> {
        corelib::Lattice::rectangular(a, b)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    #[staticmethod]
    fn triangular(period: f64) -> PyResult<Self> {
        corelib::Lattice::triangular(period)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    #[getter]
    fn a1(&self) -> Vector {
        self.0.a1
    }
    #[getter]
    fn a2(&self) -> Vector {
        self.0.a2
    }
    #[getter]
    fn area(&self) -> f64 {
        self.0.area()
    }
    #[getter]
    fn b1(&self) -> Vector {
        self.0.reciprocal().0
    }
    #[getter]
    fn b2(&self) -> Vector {
        self.0.reciprocal().1
    }
}

/// Circular inclusion with Cartesian center and radius in metres.
#[pyclass(frozen, module = "caladan")]
struct Circle(corelib::Circle);
#[pymethods]
impl Circle {
    #[new]
    #[pyo3(signature=(radius,material,center=(0.,0.)))]
    fn new(radius: f64, material: &Material, center: Vector) -> PyResult<Self> {
        let circle = corelib::Circle {
            radius,
            material: material.0.clone(),
            center,
        };
        circle.validate().map_err(PyValueError::new_err)?;
        Ok(Self(circle))
    }
    #[getter]
    fn radius(&self) -> f64 {
        self.0.radius
    }
    #[getter]
    fn center(&self) -> Vector {
        self.0.center
    }
    #[getter]
    fn material(&self) -> Material {
        Material(self.0.material.clone())
    }
}

/// A finite layer. The active flag labels a gain region without changing its index.
#[pyclass(frozen, module = "caladan")]
struct Layer(corelib::Layer);
#[pymethods]
impl Layer {
    #[new]
    #[pyo3(signature=(material,thickness,*,pattern=None,active=false))]
    fn new(
        material: &Material,
        thickness: f64,
        pattern: Option<&Circle>,
        active: bool,
    ) -> PyResult<Self> {
        let layer = corelib::Layer {
            material: material.0.clone(),
            thickness,
            pattern: pattern.map(|p| p.0.clone()),
            active,
        };
        layer.validate().map_err(PyValueError::new_err)?;
        Ok(Self(layer))
    }
    #[getter]
    fn material(&self) -> Material {
        Material(self.0.material.clone())
    }
    #[getter]
    fn pattern(&self) -> Option<Circle> {
        self.0.pattern.clone().map(Circle)
    }
    #[getter]
    fn thickness(&self) -> f64 {
        self.0.thickness
    }
    #[getter]
    fn active(&self) -> bool {
        self.0.active
    }
}

/// Layers ordered from bottom to top, sharing one in-plane lattice.
#[pyclass(frozen, module = "caladan")]
struct Structure(corelib::Structure);
#[pymethods]
impl Structure {
    #[new]
    fn new(lattice: &Lattice, layers: Vec<PyRef<'_, Layer>>) -> PyResult<Self> {
        corelib::Structure::new(lattice.0, layers.iter().map(|l| l.0.clone()).collect())
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    #[getter]
    fn lattice(&self) -> Lattice {
        Lattice(self.0.lattice())
    }
    #[getter]
    fn layers(&self) -> Vec<Layer> {
        self.0.layers().iter().cloned().map(Layer).collect()
    }
    /// Average relative permittivity weighted by exp(-i (m b1 + n b2) dot r).
    fn epsilon_fourier(&self, layer: usize, m: i32, n: i32) -> PyResult<Complex64> {
        self.0
            .epsilon_fourier(layer, m, n)
            .ok_or_else(|| PyIndexError::new_err("layer index out of range"))
    }
}

#[pymodule]
fn caladan(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Material>()?;
    m.add_class::<Lattice>()?;
    m.add_class::<Circle>()?;
    m.add_class::<Layer>()?;
    m.add_class::<Structure>()
}
