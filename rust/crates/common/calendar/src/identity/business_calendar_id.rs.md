# identity/business_calendar_id.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A calendar and a way of counting have a word that never changes, and a time zone has its name in the database. What a Book writes down has the id of its row.

<!-- Calendar business calendar id contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the business calendar id contract in Calendar `identity`. Planned Rust target: `src/identity/business_calendar_id.rs`. See pinned Calendar design at source line 368. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Bind exact business calendar definition and namespace, not display name. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Qualified registries and namespace owners
   ↓
Calendar business calendar id contract
   ↓
Stable Calendar identities
~~~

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

**Proposed; NotRun.** **Staged activation, reproducibility and approved artifact integrity (NotRun).** Prepare a candidate Calendar dataset with same row count as current but an unresolved timezone reference; block activation even with successful artifact integrity validation. An approved edition only becomes active after complete validation. Readers pinned to old edition reproduce original dates even after publication; new calls use explicit selected edition. Inject interruption immediately before/after active pointer change and reconcile original operation without duplicating update. Verify the business calendar id result tracks its own scoped evidence; an unavailable owner result stays unresolved.
