# timezones/iana/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The IANA Time Zone Database as the file `tzdata.zi`, edition 2026f, which is in the public domain. It is the file that IANA publishes, unchanged, so a new edition replaces it as a whole. On 2026-12-27 every change of every zone up to 2037 was compared with the compiled form of the same edition, 119,604 moments, and none differed. That comparison was made once and is not among the tests.

# Ownership

This file owns the timezones / iana module surface contract in Calendar `timezones/iana`. Planned Rust target: `src/timezones/iana/mod.rs`. See pinned [Calendar design](../../../CALENDAR-DESIGN.md) at source line 556. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `transition_table`, `tzdb_version`, `tzif_reader`, `validation`, `zone_index`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Licensed approved timezone dataset
   ↓
timezones / iana module surface
   ↓
Read-only zone registry
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible timezones/iana records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned data edition, qualified instant and validated candidate offset. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded validated lookup tables and limits for decoding and traversal; return availability explicitly.

# Errors

Use typed Ambiguous / Nonexistent / UnsupportedVariant / CoverageMissing outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `dataset_ref`, `zone_id`, `transition_index`, `coverage`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-B](../../../CALENDAR-ACCEPTANCE-140.md#d140-b) (NotRun). Assert both coordinated candidates for a fold and no result for a gap without explicit policy. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L556) declares this planned path. Nothing here asserts implemented behavior. Extend [D140-B](../../../CALENDAR-ACCEPTANCE-140.md#d140-b) using only scoped synthetic fixtures:

Pin synthetic transition-data edition and return exactly zero spring and two fall candidates at the defined local cut. An unverified out-of-coverage date remains unsupported instead of consulting OS defaults.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
