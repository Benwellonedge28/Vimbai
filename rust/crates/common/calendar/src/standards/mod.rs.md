# standards/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. Which edition of a standard is followed belongs to the Standards crate, which follows. The edition of the time zones is in `timezones/iana/tzdb_version.rs`.

# Ownership

This file owns the standards module surface contract in Calendar `standards`. Planned Rust target: `src/standards/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 832. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `financial_conventions`, `iana_tzdb`, `iso_8601`, `rfc_3339`, `rfc_5545`, `rfc_9557`, `standard_version`, `unicode_cldr`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Approved versioned standards profiles
   ↓
standards module surface
   ↓
Calendar interoperability registry
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible standards records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by explicit profile/edition and parsed field order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded parsers with checked length and typed failures, and never fill absent temporal required fields implicitly.

# Errors

Use typed InvalidSyntax / UnsupportedProfile / AmbiguousInput / PrecisionLoss outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `standard_id`, `edition`, `features`, `source_ref`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-E](../../CALENDAR-ACCEPTANCE-140.md#d140-e) (NotRun). Compare legacy untouched output and exact qualified round trip independently. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L832) declares this planned module, not an active implementation. Extend [D140-E](../../CALENDAR-ACCEPTANCE-140.md#d140-e) using isolated synthetic fixtures only.

Pin two approved parsing profiles and require explicit zone only under the profile that mandates it. Missing zone is rejected there; output preserves the selected standard edition.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
