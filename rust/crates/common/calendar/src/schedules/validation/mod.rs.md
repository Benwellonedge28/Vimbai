# schedules/validation/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The periods are made in order and without gaps, so there is nothing to check afterwards.

# Ownership

This file owns the schedules / validation module surface contract in Calendar `schedules/validation`. Planned Rust target: `src/schedules/validation/mod.rs`. See pinned [Calendar design](../../../CALENDAR-DESIGN.md) at source line 746. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `consistency`, `coverage`, `ordering`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Generated occurrence/period series
   ↓
schedules / validation module surface
   ↓
Schedule verification
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible schedules/validation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by unadjusted date, declared ordinal and stable role ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stream from stable checkpoint with bounded lookahead; reject invalid progression and retain role links.

# Errors

Use typed InvalidRule / CoverageMissing / UnsupportedStub / CursorInvalid outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `schedule_ref`, `validation_rule`, `edition`, `result`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-D](../../../CALENDAR-ACCEPTANCE-140.md#d140-d) (NotRun). Compare full and paged outputs, including coincident adjusted dates and stubs. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L746) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-D](../../../CALENDAR-ACCEPTANCE-140.md#d140-d) using only scoped synthetic fixtures:

Validate a configured 53rd-week attachment and an explicit excluded occurrence before projecting dates. Missing attachment is incomplete and cannot silently roll into the next year.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
