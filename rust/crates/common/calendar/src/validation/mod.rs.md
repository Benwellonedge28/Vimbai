# validation/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Each type refuses what cannot be when it is made, so there is nothing to check afterwards.

# Ownership

This file owns the validation module surface contract in Calendar `validation`. Planned Rust target: `src/validation/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 874. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `business_calendar`, `calendar`, `date`, `fiscal_calendar`, `holiday`, `instant`, `recurrence`, `registry`, `schedule`, `timezone`, `validation_report`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Staged temporal data and exact fixtures
   ↓
validation module surface
   ↓
Calendar semantic acceptance
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible validation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned fixture edition and stable ordered issue identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Isolate seeded fixtures; capture bounded memory/CPU results and avoid unverified external data.

# Errors

Use typed FixtureInvalid / SemanticMismatch / CoverageMissing / NotRun outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `check_ref`, `snapshot_ref`, `expected`, `observed`, `disposition`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-G](../../CALENDAR-ACCEPTANCE-140.md#d140-g) (NotRun). Measure outputs only after comparing recommended exact reference behavior with pinned data. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L874) declares this planned module, not an active implementation. Extend [D140-G](../../CALENDAR-ACCEPTANCE-140.md#d140-g) using isolated synthetic fixtures only.

Compare indexed and reference validation on seeded valid, ambiguous and uncovered rows under the same edition. Classifications and counts must match before timing is considered.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
