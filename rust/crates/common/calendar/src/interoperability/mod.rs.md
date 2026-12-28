# interoperability/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No calendar is exchanged with another program yet.

# Ownership

This file owns the interoperability module surface contract in Calendar `interoperability`. Planned Rust target: `src/interoperability/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 905. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `canonical_schema`, `csv`, `export`, `icalendar`, `import`, `json`, `schema_version`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Canonical temporal records and approved profiles
   ↓
interoperability module surface
   ↓
Import and export adapters
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible interoperability records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by explicit profile/edition and parsed field order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded parsers with checked length and typed failures, and never fill absent temporal required fields implicitly.

# Errors

Use typed InvalidSyntax / UnsupportedProfile / AmbiguousInput / PrecisionLoss outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `schema_rev`, `profile`, `record_ref`, `value`, `disposition`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-E](../../CALENDAR-ACCEPTANCE-140.md#d140-e) (NotRun). Compare legacy untouched output and exact qualified round trip independently. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L905) declares this planned module, not an active implementation. Extend [D140-E](../../CALENDAR-ACCEPTANCE-140.md#d140-e) using isolated synthetic fixtures only.

Export and reimport one explicit instant with its exact source precision and schema version. Unsupported precision returns PrecisionLoss without interpreting locale.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
