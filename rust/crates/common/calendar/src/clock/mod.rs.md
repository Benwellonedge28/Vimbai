# clock/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Only Common reads a clock. The clock of the system and one that is given are in `vimbai_common::temporal::clocks`.

# Ownership

This file owns the clock module surface contract in Calendar `clock`. Planned Rust target: `src/clock/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 574. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `clock`, `clock_error`, `clock_quality`, `fixed`, `monotonic`, `observation`, `simulated`, `system`, `uncertainty`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Injected observation source
   ↓
clock module surface
   ↓
Temporal stamping callers
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible clock records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by calendar or time scale, exact coordinate and declared endpoint order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check integer/rational arithmetic and valid representation before emitting output; never expose a partially converted value.

# Errors

Use typed InvalidComponent / IncompatibleBasis / PrecisionLoss / Overflow outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `instant`, `time_scale`, `quality`, `error_bound`, `source_ref`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-A](../../CALENDAR-ACCEPTANCE-140.md#d140-a) (NotRun). Check inverse or exact endpoint parity plus one unrepresentable or invalid case. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L574) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-A](../../CALENDAR-ACCEPTANCE-140.md#d140-a) using only scoped synthetic fixtures:

Inject an unavailable clock and retain qualified observation Unavailable, not epoch or previous value. Keep legacy adapter response separately without inheriting it.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
