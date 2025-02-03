//! Helpers shared by the test files. Each file uses only some of them.
#![allow(dead_code)]

/// Fails unless `a` is within `tol` of `b`, naming what was compared.
#[track_caller]
pub fn close(what: &str, a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol,
        "{what}: got {a}, expected {b} within {tol} (off by {})",
        (a - b).abs()
    );
}
