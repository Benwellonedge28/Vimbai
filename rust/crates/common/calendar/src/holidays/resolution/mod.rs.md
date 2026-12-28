# holidays/resolution/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Which holiday is kept on which day is worked out in one place, `business_days/business_calendar.rs`. Two holidays on one day are both kept there.

# Ownership

This file owns the holidays / resolution module surface contract in Calendar `holidays/resolution`. Planned Rust target: `src/holidays/resolution/mod.rs`. See pinned [Calendar design](../../../CALENDAR-DESIGN.md) at source line 609. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `conflict`, `observed_date`, `precedence`, `resolver`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Applicable holiday and override evidence
   ↓
holidays / resolution module surface
   ↓
Qualified holiday evaluation
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible holidays/resolution records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `date`, `source_ref`, `scope`, `precedence`, `disposition`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-C](../../../CALENDAR-ACCEPTANCE-140.md#d140-c) (NotRun). Vary the closure or convention edition and verify exact eligible result without rewriting earlier calculations. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L609) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-C](../../../CALENDAR-ACCEPTANCE-140.md#d140-c) using only scoped synthetic fixtures:

Pin a March 31 holiday to its exact calendar edition. A resolver pinned to an older edition cannot silently adopt new rules, and absent edition yields unresolved rather than default weekdays.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
