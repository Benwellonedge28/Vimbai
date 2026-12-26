# primitives/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Identifiers, versions, sequences, ranges and values that know their kind. Nothing in the program uses these files yet; users move over in
step 6 of the build order in `COMMON-DESIGN.md`.

# Ownership

This file owns the planned `src/primitives/mod.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Compose immutable primitives with exact semantics and no bookkeeping, control-plane or persistence ownership.

No Rust implementation exists at the planned path at the baseline.

[ids.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/ids.rs) exposes a service identifier facade. Admitted typed identity, namespaces and policy remain independent of its presentation.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 246; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Compose immutable primitives with exact semantics and no bookkeeping, control-plane or persistence ownership. Validate applicable `Namespace, TypedId, Version, BoundKind, SequenceToken` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Primitive namespace identity, version and range remain independent typed components. Explicit child contracts: `identifiers/mod.rs`, `ranges/mod.rs`, `sequences/mod.rs`, `values/mod.rs`, `versions/mod.rs`.

# Integration

```text
Declared typed key, range or sequence context
   ↓
Common primitives/mod
   ↓
Qualified primitive or typed refusal
```

No platform or domain crate is required by this primitive. Pass contextual policy explicitly rather than loading it implicitly.

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `ScopeMismatch, SequenceExhausted or InvalidRange` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `Namespace, TypedId, Version, BoundKind, SequenceToken` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

File-specific acceptance (NotRun): Two records share label but differ namespace and range-bound type; serialize and retrieve both differences.

Run [CM111-09](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-09) with focused positive/negative cases on the file rule: Compose immutable primitives with exact semantics and no bookkeeping, control-plane or persistence ownership. Validate invariance on readback and compatibility. New behavior remains NotRun.
