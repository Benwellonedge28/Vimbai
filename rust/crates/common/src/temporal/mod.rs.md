# temporal/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Dates, moments and lengths of time. Nothing in the program uses them yet, except that `src/dates.rs` counts its days here. Working days,
holidays and day counts belong to the calendar crate.

# Ownership

This file owns the planned `src/temporal/mod.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Compose civil and instant types, controlled parsing and clock interfaces without scheduling or assigning fiscal policy.

No Rust implementation exists at the planned path at the baseline.

[clock.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/clock.rs) separates optional integer epoch readings from a legacy floating seconds facade. Existing fallback behavior is compatibility behavior, not evidence that the clock read the Unix epoch.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 350; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Compose civil and instant types, controlled parsing and clock interfaces without scheduling or assigning fiscal policy. Validate applicable `CivilDate, Instant, Offset, Duration, TemporalContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Temporal facade does not equate instant and civil date or select a default offset. Explicit child contracts: `civil_date.rs`, `clocks/mod.rs`, `duration.rs`, `instant.rs`, `interval.rs`, `offset.rs`, `parsing.rs`.

# Integration

```text
Supplied date/time input and explicit clock context
   ↓
Common temporal/mod
   ↓
Qualified temporal value
```

No platform or domain crate is required by this primitive. Pass contextual policy explicitly rather than loading it implicitly.

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `AmbiguousTime, OutOfRange or InvalidInterval` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `CivilDate, Instant, Offset, Duration, TemporalContext` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

File-specific acceptance (NotRun): Supply instant T and independent civil date with offset absent; keep instant and unresolved offset separately.

Run [CM111-10](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-10) with focused positive/negative cases on the file rule: Compose civil and instant types, controlled parsing and clock interfaces without scheduling or assigning fiscal policy. Validate invariance on readback and compatibility. New behavior remains NotRun.
