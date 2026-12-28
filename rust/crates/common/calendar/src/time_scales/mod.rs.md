# time_scales/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. Nothing in the books needs a second to be told from a leap second.

# Ownership

This file owns the time scales module surface contract in Calendar `time_scales`. Planned Rust target: `src/time_scales/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 564. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `gps`, `leap_second`, `leap_second_table`, `scale_conversion`, `tai`, `unix`, `utc`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Approved time-scale data and exact instants
   ↓
time scales module surface
   ↓
Portable time-scale conversion
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible time scales records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned data edition, qualified instant and validated candidate offset. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded validated lookup tables and limits for decoding and traversal; return availability explicitly.

# Errors

Use typed Ambiguous / Nonexistent / UnsupportedVariant / CoverageMissing outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `source_scale`, `target_scale`, `data_edition`, `value`, `result`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) (NotRun). Assert both coordinated candidates for a fold and no result for a gap without explicit policy. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L564) declares this planned module, not an active implementation. Extend [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) using isolated synthetic fixtures only.

At synthetic leap boundary lacking conversion evidence keep original scale and edition with Unsupported. Do not substitute system time or silently round.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
