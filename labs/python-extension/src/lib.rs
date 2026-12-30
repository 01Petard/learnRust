use pyo3::{exceptions::PyValueError, prelude::*};

#[pyfunction]
fn dot(a: Vec<f64>, b: Vec<f64>) -> PyResult<f64> {
    if a.len() != b.len() {
        return Err(PyValueError::new_err("length mismatch"));
    }
    Ok(a.iter().zip(&b).map(|(x, y)| x * y).sum())
}

#[pymodule]
fn learn_rust_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(dot, m)?)?;
    Ok(())
}
