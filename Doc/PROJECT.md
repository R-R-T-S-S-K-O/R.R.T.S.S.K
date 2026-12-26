# R.R.T.S.S.K. Project — Architecture & Engineering Baseline (v0.1)

This document establishes the foundational engineering baseline for the **R.R.T.S.S.K.** project. Rather than claiming formal safety certification prematurely, this document defines a system designed with **safety, determinism, and verifiability as core engineering goals**.

To maintain clarity as the project evolves from initial bring-up to a mature kernel, this document is structured into three distinct categories:

1. **Architectural Decisions:** Structural and technological choices (e.g., micro-kernel topology, privilege separation).
2. **Development Rules:** Mandatory coding standards and constraints for contributors.
3. **Verification Requirements:** Criteria and evidence required to demonstrate that the implementation meets its specifications.

---

## 1. Architectural Decisions

### Language Choice: Rust

Rust is selected as the primary implementation language because it provides strict memory safety guarantees without relying on a **Garbage Collector** or introducing non-deterministic **runtime overhead**. Through its type system and ownership/borrowing model, it prevents entire classes of critical bugs at compile time within **safe Rust code**, including:

* Buffer overflows
* Use-after-free errors
* Data races

While these guarantees do not automatically extend to `unsafe` blocks, inline assembly, Foreign Function Interfaces (FFI), MMIO accesses, hardware/interrupt synchronization, or high-level logic bugs, Rust drastically reduces the surface area where these issues can occur—allowing developers to isolate and rigorously audit low-level operations.

### System Topology: Micro-Kernel

For a kernel oriented toward security and fault containment, a micro-kernel architecture is chosen over a monolithic design:

* **Fault Isolation (M-mode / U-mode Separation):** Moving non-core services (such as device drivers and file systems) to user space (U-mode) contains software crashes and limits privilege escalation. Because U-mode execution alone does not guarantee isolation, it is enforced through hardware memory protection, peripheral access control, and strict exception handling. On targets like **Hazard3**, this relies on careful management of the **Physical Memory Protection (PMP)** unit within its hardware constraints (region count and alignment/granularity limits).
* **Small and Verifiable Codebase:** Keeping the privileged kernel minimal reduces the trusted computing base (TCB), making the core codebase feasible to audit and formally verify.
* **Modular Updates:** System services can be updated or restarted independently without recompiling the core kernel. While stateless services can be restarted seamlessly, stateful device drivers require explicit lifecycle and reset protocols, as a fault may leave underlying hardware in an inconsistent or unrecoverable state.

#### Architectural Trade-offs

* **IPC & Context Switching Overhead:** Frequent communication between user-space services and the kernel via Inter-Process Communication (IPC) introduces latency driven by hardware traps, context switches, data copying, synchronization primitives, and IPC protocol design. Optimizing minimal-copy IPC paths and PMP context switching will be prioritized as the design matures.

---

## 2. Development Rules

### Unsafe Code Management

* **Safe by Default:** The crate root must enforce `#![deny(unsafe_code)]` so that all code is safe by default.
* **Dedicated Isolation:** Necessary `unsafe` operations (e.g., MMIO, inline assembly, context switching, PMP configuration) must be isolated in dedicated, minimal modules explicitly annotated with `#[allow(unsafe_code)]`.
* **Safe Abstractions:** Every public API built on top of `unsafe` internals must expose a safe interface whenever its invariants can be statically or dynamically guaranteed.
* **Explicit Safety Contracts:** Every `unsafe` function and block must document not just *why* `unsafe` is needed, but the exact **preconditions and invariants** that must hold true for the operation to remain free of Undefined Behavior (UB).

### Function Contracts & Real-Time Determinism

In a real-time kernel, redundant runtime checks add overhead and degrade execution-time predictability. Functions should not blindly validate every prerequisite at runtime; instead, contracts must be explicitly categorized:

* **Statically Guaranteed Preconditions:** Enforced at compile time using Rust's type system, visibility rules, ownership, and controlled constructors ("making invalid states unrepresentable").
* **Runtime-Checked Preconditions:** Validated dynamically only at trust boundaries (e.g., syscall/IPC entry points, external inputs) where static guarantees cannot apply.
* **Internal Invariants:** Maintained by module encapsulation and verified during testing/verification rather than redundant runtime assertions.
* **Fault/Error Conditions:** Clearly defined return errors (`Result`) or controlled fault handlers when unrecoverable hardware/system states occur.

*Note on Hardware Access:* Direct hardware interactions (MMIO, CSR manipulation, inline assembly) must be encapsulated in `unsafe` functions with explicit safety contracts detailing hardware state assumptions.

### Documentation Standards

Documentation must prioritize **code verifiability and auditability** rather than artificially inflating comment counts.

* **File Headers:** Every source file must start with the standard **License Header** and top-level module documentation (`//!`) explaining its architectural role.

| Element | Documentation Requirement |
| :--- | :--- |
| **Public APIs** | Comprehensive documentation (`///`) covering behavior, arguments, return values, error conditions, and usage examples where helpful. |
| **Private Functions** | Documented proportionally to their complexity (trivial helpers do not require boilerplate comments). |
| **`unsafe` Functions & Blocks** | Explicit `# Safety` section detailing all invariants required to prevent Undefined Behavior. |
| **Non-trivial Algorithms** | Clear explanation of the underlying logic, design choices, and maintained invariants. |
| **Hardware Workarounds** | Explicit rationale explaining *why* the workaround is needed, referencing hardware errata or datasheets. |

### Compile-Time and Boot-Time Execution

R.R.T.S.S.K. shall prioritize performing as much work as reasonably possible at compile time or during system initialization, rather than deferring it to runtime.

The objective is to reduce runtime complexity, improve temporal predictability, and detect configuration errors as early as possible.

* **Compile-Time Configuration:** Hardware capabilities, target-specific parameters, memory layouts, and static kernel configurations should be determined and validated at compile time whenever feasible.
* **Static Allocation:** Prefer statically allocated memory and compile-time-sized data structures over dynamic allocation, particularly in critical execution paths.### Compile-Time and Boot-Time Execution

R.R.T.S.S.K. shall prioritize performing as much work as reasonably possible at compile time or during system initialization, rather than deferring it to runtime.

The objective is to reduce runtime complexity, improve temporal predictability, and detect configuration errors as early as possible.

* **Compile-Time Configuration:** Hardware capabilities, target-specific parameters, memory layouts, and static kernel configurations should be determined and validated at compile time whenever feasible.
* **Static Allocation:** Prefer statically allocated memory and compile-time-sized data structures over dynamic allocation, particularly in critical execution paths.
* **Initialization Before Runtime:** Initialize hardware interfaces, kernel data structures, memory protection regions, and other required subsystems during boot, before entering normal operation.
* **Early Validation:** Validate configuration constraints, resource availability, and initialization dependencies before enabling normal kernel operation.
* **Runtime Minimization:** Avoid unnecessary runtime configuration, initialization, dynamic resource discovery, and repeated validation when equivalent guarantees can be established earlier.

These principles must not override safety or correctness requirements. Runtime checks remain mandatory whenever conditions depend on external inputs, hardware state, concurrency, or other properties that cannot be reliably established beforehand.

All initialization procedures must have defined ordering, failure handling, and completion criteria. Their execution time and resource requirements should be evaluated according to their impact on system startup and real-time behavior.
