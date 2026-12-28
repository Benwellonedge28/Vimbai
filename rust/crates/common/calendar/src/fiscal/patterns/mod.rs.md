# fiscal/patterns/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files that exist here.

# Ownership

This file owns the fiscal / patterns module surface contract in Calendar `fiscal/patterns`. Planned Rust target: `src/fiscal/patterns/mod.rs`. See pinned [Calendar design](../../../CALENDAR-DESIGN.md) at source line 687. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `calendar_year`, `custom`, `fifty_three_week`, `fifty_two_week`, `five_four_four`, `four_five_four`, `four_four_five`, `offset_year`, `thirteen_period`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Approved fiscal anchor and pattern
   ↓
fiscal / patterns module surface
   ↓
Fiscal period sequence
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible fiscal/patterns records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by unadjusted date, declared ordinal and stable role ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stream from stable checkpoint with bounded lookahead; reject invalid progression and retain role links.

# Errors

Use typed InvalidRule / CoverageMissing / UnsupportedStub / CursorInvalid outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `pattern_ref`, `edition`, `anchor`, `weeks`, `extra_period_policy`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-D](../../../CALENDAR-ACCEPTANCE-140.md#d140-d) (NotRun). Compare full and paged outputs, including coincident adjusted dates and stubs. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L687) declares this planned module, not an active implementation. Extend [D140-D](../../../CALENDAR-ACCEPTANCE-140.md#d140-d) using isolated synthetic fixtures only.

Pin a 4-4-5 fiscal pattern and add week 53 only to the approved final period. Missing week-53 rule produces unqualified rather than automatic spillover.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
