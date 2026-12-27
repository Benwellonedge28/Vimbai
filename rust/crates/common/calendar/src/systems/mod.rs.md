# systems/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Ten other calendars. A record keeps the day itself, and a calendar only says how it is called. Every day from 1697 to 2325 that a calendar reaches was compared once, on 2026-12-27, with the Unicode library ICU 78, and every seventh day of the Julian calendar with the package `convertdate`. None differed. That comparison is not among the tests.

# Ownership

This file owns the systems module surface contract in Calendar `systems`. Planned Rust target: `src/systems/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 409. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `calendar_algorithm`, `calendar_capabilities`, `calendar_definition`, `calendar_system`, `calendar_variant`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Registered and approved calendar definitions
   ↓
systems module surface
   ↓
Variant conversion adapters
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible systems records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned data edition, qualified instant and validated candidate offset. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded validated lookup tables and limits for decoding and traversal; return availability explicitly.

# Errors

Use typed Ambiguous / Nonexistent / UnsupportedVariant / CoverageMissing outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `system_ref`, `variant_ref`, `data_edition`, `endpoints`, `capability`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) (NotRun). Assert both coordinated candidates for a fold and no result for a gap without explicit policy. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L409) declares this planned module, not an active implementation. Extend [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) using isolated synthetic fixtures only.

Unknown calendar variant yields unsupported without invoking defaults. An approved injected variant dispatches only its own frozen reference data.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
