# diagnostics/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No official list of holidays or other calendar data is taken from outside. The only outside data, the time zones, comes with the program.

# Ownership

This file owns the diagnostics module surface contract in Calendar `diagnostics`. Planned Rust target: `src/diagnostics/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 936. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `calendar_coverage`, `clock_quality`, `diagnostic`, `holiday_coverage`, `registry_health`, `timezone_coverage`, `unresolved_dates`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Qualified validation outputs
   ↓
diagnostics module surface
   ↓
Calendar evidence and readiness review
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible diagnostics records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned fixture edition and stable ordered issue identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Isolate seeded fixtures; capture bounded memory/CPU results and avoid unverified external data.

# Errors

Use typed FixtureInvalid / SemanticMismatch / CoverageMissing / NotRun outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `check_id`, `source_ref`, `scope`, `coverage`, `disposition`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-G](../../CALENDAR-ACCEPTANCE-140.md#d140-g) (NotRun). Measure outputs only after comparing recommended exact reference behavior with pinned data. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L936) declares this planned module, not an active implementation. Extend [D140-G](../../CALENDAR-ACCEPTANCE-140.md#d140-g) using isolated synthetic fixtures only.

A seeded unsupported local time produces explicit coverage unavailable, not a healthy or zero value. Preserve diagnostic edition and stable classification across pages.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
