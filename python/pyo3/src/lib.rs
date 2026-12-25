//! The pyo3 module `pyrmathextreme._native_pyo3`: the exception classes of `pyrmathextreme._errors`.
//!
//! Each class has the name, the bases and the fields of the class in `python/pyrmathextreme/_errors.py`.
//! A core error goes to the C result code of the C library (`error_code` of the capi crate), and
//! the code goes to the class that the ctypes layer raises for that code.

use pyo3::exceptions::{PyArithmeticError, PyException, PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_extreme::Error;

mod functions;
mod keep;
use ricemath_extreme_capi::{
    RM_EXTREME_INVALID_INPUT, RM_EXTREME_NO_CONVERGENCE, RM_EXTREME_NO_VALUE,
    RM_EXTREME_NULL_POINTER, RM_EXTREME_PANIC, RM_EXTREME_UNKNOWN_ERROR, error_code,
    rm_extreme_error_kind,
};

/// The error kind of an invalid standard deviation; it raises `InvalidInputError`.
const INVALID_STD_DEV: i32 = 7;

/// The full name of this module.
const MODULE: &str = "pyrmathextreme._native_pyo3";

/// The base class of every error of the library.
const BASE: &str = "ExtremeError";

/// The fields of an error instance that come from the detail struct of the C library.
const DETAIL_FIELDS: [&str; 5] = [
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The class name, the kind and the doc line of each subclass, in the order of `_errors.py`.
const SUBCLASSES: [(&str, i32, &str); 6] = [
    (
        "InvalidInputError",
        RM_EXTREME_INVALID_INPUT,
        "An input is not valid.",
    ),
    (
        "NoValueError",
        RM_EXTREME_NO_VALUE,
        "The result has no finite value.",
    ),
    (
        "NoConvergenceError",
        RM_EXTREME_NO_CONVERGENCE,
        "The iteration did not converge.",
    ),
    (
        "NullPointerError",
        RM_EXTREME_NULL_POINTER,
        "A pointer was null.",
    ),
    (
        "PanicError",
        RM_EXTREME_PANIC,
        "The library caught an internal error.",
    ),
    (
        "UnknownError",
        RM_EXTREME_UNKNOWN_ERROR,
        "The error is unknown to this version.",
    ),
];

/// The name of the kind of a full result code, as `rm_extreme_error_kind_name` gives it.
fn kind_name(status: i32) -> &'static str {
    match rm_extreme_error_kind(status) {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "no_convergence",
        4 => "null_pointer",
        5 => "panic",
        6 => "unknown_error",
        _ => "unknown",
    }
}

/// The builtin second base of a subclass of the given kind (as in `_errors.py`).
fn builtin_base(py: Python<'_>, kind: i32) -> Bound<'_, PyType> {
    match kind {
        RM_EXTREME_INVALID_INPUT | RM_EXTREME_NULL_POINTER => py.get_type::<PyValueError>(),
        RM_EXTREME_NO_VALUE | RM_EXTREME_NO_CONVERGENCE => py.get_type::<PyArithmeticError>(),
        _ => py.get_type::<PyRuntimeError>(),
    }
}

/// Makes a class with `type(name, bases, namespace)`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The class that the ctypes layer raises for a full result code: the class of its kind, else
/// `UnknownError`.
fn class_of<'py>(module: &Bound<'py, PyModule>, status: i32) -> PyResult<Bound<'py, PyAny>> {
    let mut kind = rm_extreme_error_kind(status);
    if kind == INVALID_STD_DEV {
        kind = RM_EXTREME_INVALID_INPUT;
    }
    let name = SUBCLASSES
        .iter()
        .find(|(_, k, _)| *k == kind && kind != RM_EXTREME_UNKNOWN_ERROR)
        .map_or("UnknownError", |(n, _, _)| *n);
    module.getattr(name)
}

/// The error instance of a full result code, with the fields of `ExtremeError` in `_errors.py`.
fn error_of_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<PyErr> {
    let module = PyModule::import(py, MODULE)?;
    let class = class_of(&module, status)?;
    let kind_name = kind_name(status);
    let instance = class.call1((format!("{kind_name} {name}: {reason}"),))?;
    instance.setattr("status", status)?;
    instance.setattr("kind", rm_extreme_error_kind(status))?;
    instance.setattr("kind_name", kind_name)?;
    instance.setattr("name", name)?;
    instance.setattr("reason", reason)?;
    let position = (status >= 256).then_some((status >> 8) - 1);
    instance.setattr("position", position)?;
    for field in DETAIL_FIELDS {
        instance.setattr(field, py.None())?;
    }
    Ok(PyErr::from_value(instance))
}

/// The Python error of a core error; `inputs` are the C parameter names of the function.
fn error_of(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (name, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    error_of_status(py, error_code(e, inputs), name, reason).unwrap_or_else(|err| err)
}

/// Raises the class of a full C result code with the given field name and reason.
#[pyfunction]
fn raise_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<()> {
    Err(error_of_status(py, status, name, reason)?)
}

/// Raises the Python error of a core error of the given kind (1, 2 or 3) of a function with the
/// C parameters `loc`, `scale`, `shape`; the invalid input is `scale`.
#[pyfunction]
fn raise_core(py: Python<'_>, kind: i32) -> PyResult<()> {
    let e = match kind {
        RM_EXTREME_INVALID_INPUT => Error::InvalidInput {
            name: "scale",
            reason: "must be positive",
        },
        RM_EXTREME_NO_VALUE => Error::NoValue {
            reason: "no finite value",
        },
        RM_EXTREME_NO_CONVERGENCE => Error::NoConvergence {
            reason: "no convergence",
        },
        _ => return Err(PyTypeError::new_err("kind must be 1, 2 or 3")),
    };
    Err(error_of(py, &e, &["loc", "scale", "shape"]))
}

/// The module `pyrmathextreme._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let base = make_class(
        py,
        BASE,
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        "A failed call: the status and the detail of the C library.",
    )?;
    module.add(BASE, &base)?;
    let classes = PyDict::new(py);
    for (name, kind, doc) in SUBCLASSES {
        let bases = PyTuple::new(py, [base.clone(), builtin_base(py, kind).into_any()])?;
        let class = make_class(py, name, &bases, doc)?;
        if kind != RM_EXTREME_UNKNOWN_ERROR {
            classes.set_item(kind, &class)?;
        }
        module.add(name, class)?;
    }
    if let Some(class) = classes.get_item(RM_EXTREME_INVALID_INPUT)? {
        classes.set_item(INVALID_STD_DEV, class)?;
    }
    module.add("CLASSES", classes)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core, module)?)?;
    functions::add_functions(module)?;
    Ok(())
}
