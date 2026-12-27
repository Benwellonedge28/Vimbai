# primitives/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The basic types are in `vimbai_common::temporal`, and they refuse what does not fit.

# Ownership

This file owns the primitives module surface contract in Calendar `primitives`. Planned Rust target: `src/primitives/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 382. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `checked_arithmetic`, `duration`, `epoch_day`, `instant`, `precision`, `time_of_day`, `time_scale`, `uncertainty`, `utc_offset`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Exact temporal inputs
   ↓
primitives module surface
   ↓
Calendar arithmetic and conversions
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible primitives records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by calendar or time scale, exact coordinate and declared endpoint order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check integer/rational arithmetic and valid representation before emitting output; never expose a partially converted value.

# Errors

Use typed InvalidComponent / IncompatibleBasis / PrecisionLoss / Overflow outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `value`, `unit`, `scale`, `precision`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-A](../../CALENDAR-ACCEPTANCE-140.md#d140-a) (NotRun). Check inverse or exact endpoint parity plus one unrepresentable or invalid case. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L382) declares this planned module, not an active implementation. Extend [D140-A](../../CALENDAR-ACCEPTANCE-140.md#d140-a) using isolated synthetic fixtures only.

At the representable date edge adding duration returns overflow, never wraps. A valid civil-day value without zone remains a civil day, not a guessed instant.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
