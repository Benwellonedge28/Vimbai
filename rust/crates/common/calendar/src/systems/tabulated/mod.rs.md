# systems/tabulated/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The one table there is stands in `systems/islamic/umm_al_qura.rs`, with the years it covers.

# Ownership

This file owns the systems / tabulated module surface contract in Calendar `systems/tabulated`. Planned Rust target: `src/systems/tabulated/mod.rs`. See pinned [Calendar design](../../../CALENDAR-DESIGN.md) at source line 478. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `coverage`, `date_table`, `lookup`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Approved published date table
   ↓
systems / tabulated module surface
   ↓
Calendar table lookup
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible systems/tabulated records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned data edition, qualified instant and validated candidate offset. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded validated lookup tables and limits for decoding and traversal; return availability explicitly.

# Errors

Use typed Ambiguous / Nonexistent / UnsupportedVariant / CoverageMissing outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `table_ref`, `date_key`, `canonical_day`, `coverage`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-B](../../../CALENDAR-ACCEPTANCE-140.md#d140-b) (NotRun). Assert both coordinated candidates for a fold and no result for a gap without explicit policy. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L478) declares this planned module, not an active implementation. Extend [D140-B](../../../CALENDAR-ACCEPTANCE-140.md#d140-b) using isolated synthetic fixtures only.

Refuse to resolve a missing row within the pinned date table or use nearest date. Covered row replay selects the same record and edition.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
