# Unlikely Likely

## 1.0.0 Unlikely and Likely Function Limit Cases

The `unlikely` and `likely` functions are usable via `use crate::hint::{unlikely, likely};`. They rely on an internal `#[cold]` helper function (`cold_path()`) to propagate branch weights to LLVM without requiring unstable compiler intrinsics.

```rust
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
```

From a functional correctness standpoint, these functions never alter program behavior or introduce undefined behavior: they always return `b` unchanged. However, there are several edge cases where the compiler (LLVM) may ignore the hint or produce no measurable effect.

### 1.1.0 Low Optimizations

Compiling with `opt-level = 0` (typical debug builds), LLVM does not reorder basic blocks based on branch weights. The functions are still executed or inlined, but the hint has no practical effect on code layout.

When compiling with size-focused optimization levels such as `opt-level = "z"` (or occasionally `"s"`), the compiler may also ignore block reordering if it would increase the resulting binary size.

### 1.2.0 Compile-Time and `const` Evaluation

If the condition `b` can be determined statically at compile time (e.g., `unlikely(true)` or a value derived from constants/generics), the compiler eliminates the branch directly, making `cold_path()` a no-op.

Inside `const` contexts (`const` items or `static` initializers), these functions are evaluated at compile time as `const fn` and simply return `b`; branch-prediction hints do not apply.

### 1.3.0 Branchless Code Generation

For very small branches (such as simple assignments or value selection):

```rust
let x = if unlikely(cond) { 1 } else { 0 };
```

LLVM may optimize the code into a branchless instruction sequence (e.g., conditional moves or bitwise arithmetic). Because no actual branch instruction is emitted, there is no jump to predict and the hint vanishes.

### 1.4.0 LLVM Optimization Passes and Hint Loss

Unlike the unstable `core::intrinsics::unlikely` intrinsic (which emits explicit `llvm.expect` metadata), the `#[cold] const fn cold_path() {}` pattern relies on LLVM propagating branch weights from calls to cold functions.

* Keeping `cold_path()` without `#[inline(always)]` avoids premature no-op elimination before branch weights are recorded.
* Even so, aggressive optimization passes (such as *jump threading*, *simplifycfg*, or merging identical basic blocks) can occasionally drop the branch-weight metadata before basic-block layout.

### 1.5.0 Simple In-Order Microcontrollers

On small in-order RISC-V cores without complex dynamic branch predictors (such as the Hazard3 cores on the RP2350), the hint can still help by keeping the hot path in **fall-through** order and improving instruction prefetch/cache locality. However, the measurable performance gain is typically smaller (often just a few clock cycles) compared to larger out-of-order processors.