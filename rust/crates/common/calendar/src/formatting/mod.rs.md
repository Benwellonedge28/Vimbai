# formatting/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A day and a moment are written by `Display` of their type in `vimbai_common::temporal`.

# Ownership

This file owns the formatting module surface contract in Calendar `formatting`. Planned Rust target: `src/formatting/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 809. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `date`, `datetime`, `duration`, `fiscal_period`, `format_definition`, `instant`, `interval`, `time`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Canonical temporal values and locale profiles
   ↓
formatting module surface
   ↓
Human or wire formats
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible formatting records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by explicit profile/edition and parsed field order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded parsers with checked length and typed failures, and never fill absent temporal required fields implicitly.

# Errors

Use typed InvalidSyntax / UnsupportedProfile / AmbiguousInput / PrecisionLoss outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `profile_ref`, `source_kind`, `precision`, `text`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-E](../../CALENDAR-ACCEPTANCE-140.md#d140-e) (NotRun). Compare legacy untouched output and exact qualified round trip independently. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L809) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-E](../../CALENDAR-ACCEPTANCE-140.md#d140-e) using only scoped synthetic fixtures:

Render the same exact civil date in two fixture locales without changing stored calendar ID or underlying instant. Fail a requested exact round trip rather than silently dropping precision.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
