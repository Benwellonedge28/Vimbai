# conventions/business_day/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files that exist here.

# Ownership

This file owns the conventions / business day module surface contract in Calendar `conventions/business_day`. Planned Rust target: `src/conventions/business_day/mod.rs`. See pinned [Calendar design](../../../CALENDAR-DESIGN.md) at source line 636. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `convention`, `custom`, `following`, `modified_following`, `modified_preceding`, `nearest`, `preceding`, `unadjusted`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Versioned convention and business calendar
   ↓
conventions / business day module surface
   ↓
Adjusted calendar date
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible conventions/business day records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `convention_ref`, `calendar_ref`, `anchor`, `direction`, `result`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-C](../../../CALENDAR-ACCEPTANCE-140.md#d140-c) (NotRun). Vary the closure or convention edition and verify exact eligible result without rewriting earlier calculations. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L636) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-C](../../../CALENDAR-ACCEPTANCE-140.md#d140-c) using only scoped synthetic fixtures:

Under March 31 holiday, Following returns April 1 and Modified Following returns March 28. Persist convention type and edition so equal displayed dates cannot collapse unlike bases.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
