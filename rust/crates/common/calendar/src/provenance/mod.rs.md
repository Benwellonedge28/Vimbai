# provenance/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No official list of holidays or other calendar data is taken from outside. The only outside data, the time zones, comes with the program. Whom to take holidays from is an open question for the owner.

# Ownership

This file owns the provenance module surface contract in Calendar `provenance`. Planned Rust target: `src/provenance/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 888. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `authority_reference`, `licensing`, `publication`, `source_history`, `source_reference`, `verification_status`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

```text
Approved calendar data owners
   ↓
provenance module surface
   ↓
Calendar evidence qualification
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible provenance records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by snapshot edition, authorized namespace and stable definition identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Validate in isolated staged state with bounded decoding; only a fully qualified durable edition can activate.

# Errors

Use typed SourceUnapproved / ConflictingDefinition / SnapshotMissing / ActivationBlocked outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `source_ref`, `issuer_ref`, `edition`, `scope`, `license`, `status`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

See [D140-F](../../CALENDAR-ACCEPTANCE-140.md#d140-f) (NotRun). Keep row count unchanged while corrupting one semantic reference; reject activation and preserve current readers. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L888) declares this planned module, not an active implementation. Extend [D140-F](../../CALENDAR-ACCEPTANCE-140.md#d140-f) using isolated synthetic fixtures only.

When later-published S2 has an earlier effective date, historical S1 readers retain original source, publication time, authority and status without substituting S2.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
