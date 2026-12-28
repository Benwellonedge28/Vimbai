# historical/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No record from before 1900 is kept yet. Such a day can be written with the Julian calendar.

# Ownership

This file owns the historical module surface contract in Calendar `historical`. Planned Rust target: `src/historical/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 776. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `calendar_reform`, `historical_date`, `historical_era`, `historical_holiday`, `historical_resolution`, `historical_timezone`, `missing_dates`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Approved historical sources
   ↓
historical module surface
   ↓
Coverage-aware historical conversion
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible historical records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned data edition, qualified instant and validated candidate offset. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded validated lookup tables and limits for decoding and traversal; return availability explicitly.

# Errors

Use typed Ambiguous / Nonexistent / UnsupportedVariant / CoverageMissing outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `variant_ref`, `source_ref`, `effective_at`, `coverage`, `status`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) (NotRun). Assert both coordinated candidates for a fold and no result for a gap without explicit policy. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L776) declares this planned module, not an active implementation. Extend [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) using isolated synthetic fixtures only.

An unavailable historical reform date remains outside qualified historical coverage. Retain the recorded civil reference rather than defaulting to proleptic Gregorian or modern offset.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
