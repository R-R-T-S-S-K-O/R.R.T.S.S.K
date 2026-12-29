//! Branch-prediction hints for hot and cold execution paths.

/// Marks the enclosing branch as unlikely to be taken.
#[cold]
const fn cold_path() {}

/// Hints to the compiler that `b` is unlikely to be `true`.
///
/// Returns `b` unchanged.
#[inline(always)]
pub const fn unlikely(b: bool) -> bool {
    if b {
        cold_path();
    }
    b
}

/// Hints to the compiler that `b` is likely to be `true`.
///
/// Returns `b` unchanged.
#[inline(always)]
pub const fn likely(b: bool) -> bool {
    if !b {
        cold_path();
    }
    b
}