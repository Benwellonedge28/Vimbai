# holidays/rules/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files that exist here.

# Ownership

This file owns the holidays / rules module surface contract in Calendar `holidays/rules`. Planned Rust target: `src/holidays/rules/mod.rs`. See pinned [Calendar design](../../../CALENDAR-DESIGN.md) at source line 598. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `calendar_reference`, `easter`, `fixed_date`, `lunar_reference`, `one_off`, `published_date`, `relative_date`, `weekday_occurrence`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Registered dated holiday definitions
   ↓
holidays / rules module surface
   ↓
Holiday occurrence generation
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible holidays/rules records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `rule_ref`, `edition`, `basis`, `date`, `coverage`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-C](../../../CALENDAR-ACCEPTANCE-140.md#d140-c) (NotRun). Vary the closure or convention edition and verify exact eligible result without rewriting earlier calculations. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L598) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-C](../../../CALENDAR-ACCEPTANCE-140.md#d140-c) using only scoped synthetic fixtures:

A declared shortened working day closes at noon; a fixture's explicit half-open clock qualifies 11:59 but not noon. Do not infer full-day open from a working-date flag.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
