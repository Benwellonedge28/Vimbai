# business_days/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files that exist here.

# Ownership

This file owns the business days module surface contract in Calendar `business_days`. Planned Rust target: `src/business_days/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 616. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `business_calendar`, `business_calendar_definition`, `business_day_addition`, `business_day_count`, `business_day_search`, `business_hours`, `calendar_composition`, `exceptional_working_day`, `joint_calendar`, `non_working_day`, `partial_working_day`, `weekend_rule`, `working_day`, `working_week`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Versioned working-day and holiday definitions
   ↓
business days module surface
   ↓
Business-day calculations
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible business days records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `calendar_ref`, `edition`, `date`, `working_intervals`, `coverage`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-C](../../CALENDAR-ACCEPTANCE-140.md#d140-c) (NotRun). Vary the closure or convention edition and verify exact eligible result without rewriting earlier calculations. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L616) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-C](../../CALENDAR-ACCEPTANCE-140.md#d140-c) using only scoped synthetic fixtures:

With Monday March 31 a holiday, query March 31 as nonworking and April 1 as working under the selected fixture edition. Retiring the edition does not change historical results.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
