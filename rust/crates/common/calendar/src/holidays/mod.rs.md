# holidays/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files that exist here. No list of a country's holidays is in Vimbai: the business writes down its own.

# Ownership

This file owns the holidays module surface contract in Calendar `holidays`. Planned Rust target: `src/holidays/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 586. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `exceptional_closure`, `holiday`, `holiday_calendar`, `holiday_category`, `holiday_definition`, `holiday_status`, `jurisdiction_scope`, `observance`, `substitution`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Authorized closure and observance data
   ↓
holidays module surface
   ↓
Working-day resolver
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible holidays records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `holiday_ref`, `jurisdiction_ref`, `date`, `observance`, `source_rev`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-C](../../CALENDAR-ACCEPTANCE-140.md#d140-c) (NotRun). Vary the closure or convention edition and verify exact eligible result without rewriting earlier calculations. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L586) declares this planned module, not an active implementation. Extend [D140-C](../../CALENDAR-ACCEPTANCE-140.md#d140-c) using isolated synthetic fixtures only.

March 31 is a verified holiday in one fixture calendar but absent in another. Unknown coverage is unresolved, not Working, and cannot qualify the other scope.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
