# localisation/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files that exist here.

# Ownership

This file owns the localisation module surface contract in Calendar `localisation`. Planned Rust target: `src/localisation/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 820. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `calendar_preferences`, `date_pattern`, `era_names`, `locale_reference`, `month_names`, `numeral_system`, `time_pattern`, `week_preferences`, `weekday_names`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Approved locale data and rendering preferences
   ↓
localisation module surface
   ↓
Localized calendar presentation
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible localisation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by explicit profile/edition and parsed field order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded parsers with checked length and typed failures, and never fill absent temporal required fields implicitly.

# Errors

Use typed InvalidSyntax / UnsupportedProfile / AmbiguousInput / PrecisionLoss outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `locale_ref`, `data_rev`, `calendar_ref`, `pattern`, `text`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-E](../../CALENDAR-ACCEPTANCE-140.md#d140-e) (NotRun). Compare legacy untouched output and exact qualified round trip independently. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L820) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-E](../../CALENDAR-ACCEPTANCE-140.md#d140-e) using only scoped synthetic fixtures:

Swap locale formatting of a stored civil input while leaving its date, source precision and zone status intact. A display choice cannot turn missing zone into an inferred instant.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
