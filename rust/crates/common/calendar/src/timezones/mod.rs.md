# timezones/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What day and time it is in a place. The moment is always given, and nothing here reads a clock. The names of the database are answered by `names`, and its edition by `version`.

# Ownership

This file owns the timezones module surface contract in Calendar `timezones`. Planned Rust target: `src/timezones/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 540. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `alias`, `ambiguous_time`, `daylight_saving`, `fixed_offset`, `historical_offset`, `jurisdiction_mapping`, `local_resolution`, `nonexistent_time`, `timezone`, `timezone_definition`, `timezone_version`, `transition`, `zoned_datetime`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Authorized zone registry and civil timestamp
   ↓
timezones module surface
   ↓
Zoned instant candidates
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible timezones records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned data edition, qualified instant and validated candidate offset. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded validated lookup tables and limits for decoding and traversal; return availability explicitly.

# Errors

Use typed Ambiguous / Nonexistent / UnsupportedVariant / CoverageMissing outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `zone_ref`, `zone_edition`, `local_time`, `offset`, `disambiguation`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) (NotRun). Assert both coordinated candidates for a fold and no result for a gap without explicit policy. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L540) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-B](../../CALENDAR-ACCEPTANCE-140.md#d140-b) using only scoped synthetic fixtures:

Fixture local 02:30 spring gap yields zero candidates and autumn fold yields 00:30Z and 01:30Z. Reject returns ambiguity, and Earlier selects only the former without guessing system timezone.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
