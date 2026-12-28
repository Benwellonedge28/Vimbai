# identity/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A calendar and a way of counting have a word that never changes, and a time zone has its name in the database. What a Book writes down has the id of its row.

# Ownership

This file owns the identity module surface contract in Calendar `identity`. Planned Rust target: `src/identity/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 370. This target is not implemented at the pin.


Exact planned placement: [pinned master](../../CALENDAR-DESIGN.md) at source line 370; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `business_calendar_id`, `calendar_definition_id`, `calendar_id`, `convention_id`, `fiscal_calendar_id`, `holiday_calendar_id`, `namespace`, `snapshot_id`, `timezone_id`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

Reconciliation rule: Identity facade preserves each calendar identifier kind, namespace and snapshot edition as distinct stable typed references; an identically named time zone or holiday calendar cannot substitute for its sibling. Explicit child contracts: `business_calendar_id.rs`, `calendar_definition_id.rs`, `calendar_id.rs`, `convention_id.rs`, `fiscal_calendar_id.rs`, `holiday_calendar_id.rs`, `namespace.rs`, `snapshot_id.rs`, `timezone_id.rs`.

# Integration

```text
Qualified registries and namespace owners
   ↓
identity module surface
   ↓
Stable Calendar identities
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

# Scalability

No semantic limit is imposed on eligible identity records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by snapshot edition, authorized namespace and stable definition identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Validate in isolated staged state with bounded decoding; only a fully qualified durable edition can activate.

# Errors

Use typed SourceUnapproved / ConflictingDefinition / SnapshotMissing / ActivationBlocked outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `namespace`, `id`, `edition`, `scope`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

File-specific acceptance (NotRun): Given holiday calendar H and timezone T with the same display label, a synthetic snapshot referring to T in its holiday-calendar slot must be rejected without changing row count or active edition; a snapshot with H resolves both typed references.

See [D140-F](../../CALENDAR-ACCEPTANCE-140.md#d140-f) (NotRun). Keep row count unchanged while corrupting one semantic reference; reject activation and preserve current readers. Assert the precise invariant above and check both prior and resulting committed state.
