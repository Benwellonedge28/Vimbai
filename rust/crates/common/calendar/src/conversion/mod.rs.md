# conversion/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Days are converted between calendars in `systems/calendar_system.rs`.

# Ownership

This file owns the conversion module surface contract in Calendar `conversion`. Planned Rust target: `src/conversion/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 492. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `calendar_conversion`, `conversion_result`, `epoch_day`, `era_conversion`, `instant_conversion`, `local_conversion`, `offset_conversion`, `ordinal_conversion`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Pinned civil and scale definitions
   ↓
conversion module surface
   ↓
Temporal conversion results
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible conversion records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by calendar or time scale, exact coordinate and declared endpoint order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check integer/rational arithmetic and valid representation before emitting output; never expose a partially converted value.

# Errors

Use typed InvalidComponent / IncompatibleBasis / PrecisionLoss / Overflow outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `source_kind`, `target_kind`, `input`, `snapshot_ref`, `outcome`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

Retain [D140-A](../../CALENDAR-ACCEPTANCE-140.md#d140-a) for related regression evidence. The primary module fixture is [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) (NotRun). Check inverse or exact endpoint parity plus one unrepresentable or invalid case. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L492) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) using only scoped synthetic fixtures:

On synthetic Zone/Test at the fall fold, a local observation has two exact instant candidates. Neither conversion branch may erase its reported local time or choose current system offset.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
