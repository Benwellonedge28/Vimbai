# primitives/sequences/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `representation`, `progression` and `exhaustion`. Handing out the real next number belongs to whoever keeps the sequence.

# Ownership

This file owns the planned `src/primitives/sequences/mod.rs` responsibility in the [Common design](../../../COMMON-DESIGN.md). Manage checked sequence representations without defining distributed consensus or ordering across independent lineages.

No Rust implementation exists at the planned path at the baseline.


Exact planned placement: [pinned master](../../../COMMON-DESIGN.md) at source line 260; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Manage checked sequence representations without defining distributed consensus or ordering across independent lineages. Validate applicable `Namespace, TypedId, Version, BoundKind, SequenceToken` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Sequence tokens belong to one lineage; different lineages do not imply ordering. Explicit child contracts: `exhaustion.rs`, `progression.rs`, `representation.rs`.

# Integration

```text
Declared typed key, range or sequence context
   ↓
Common primitives/sequences/mod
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

File-specific acceptance (NotRun): Compare token 1 from lineage A and token 1 from B; return distinct or incomparable result rather than equality.

Run [CM111-09](../../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-09) with focused positive/negative cases on the file rule: Manage checked sequence representations without defining distributed consensus or ordering across independent lineages. Validate invariance on readback and compatibility. New behavior remains NotRun.
