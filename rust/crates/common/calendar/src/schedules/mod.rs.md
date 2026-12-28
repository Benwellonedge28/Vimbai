# schedules/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files that exist here.

# Ownership

This file owns the schedules module surface contract in Calendar `schedules`. Planned Rust target: `src/schedules/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 721. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `adjustment`, `anchor`, `backward_generation`, `duplicate_dates`, `fixing_lag`, `forward_generation`, `frequency`, `payment_lag`, `schedule_definition`, `schedule_generator`, `schedule_occurrence`, `schedule_period`, `schedule_request`, `schedule_version`, `settlement_lag`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Qualified date terms and conventions
   ↓
schedules module surface
   ↓
Immutable schedule occurrences
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible schedules records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by unadjusted date, declared ordinal and stable role ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stream from stable checkpoint with bounded lookahead; reject invalid progression and retain role links.

# Errors

Use typed InvalidRule / CoverageMissing / UnsupportedStub / CursorInvalid outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `schedule_ref`, `anchor`, `calendar_rev`, `convention_rev`, `occurrence_id`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-D](../../CALENDAR-ACCEPTANCE-140.md#d140-d) (NotRun). Compare full and paged outputs, including coincident adjusted dates and stubs. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L721) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-D](../../CALENDAR-ACCEPTANCE-140.md#d140-d) using only scoped synthetic fixtures:

Two nominal schedule items adjust to the same business date. Preserve both IDs with their original nominal endpoints; query complete and paged paths agree in identity and order.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
