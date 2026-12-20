<!-- Src Persistence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `consistency.rs`, `historical_snapshot_reference.rs`, `idempotency_records.rs`, `operation_state.rs`, `pagination.rs`, `revision_control.rs`. The pinned owner design declares `src/persistence/mod.rs` at line 2745.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `consistency`, `historical_snapshot_reference`, `idempotency_records`, `operation_state`, `pagination`, `revision_control`, `transaction_requirements`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `consistency.rs`, `historical_snapshot_reference.rs`, `idempotency_records.rs`, `operation_state.rs`, `pagination.rs`, `revision_control.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized Departmental commands
   ↓
Src Persistence interface composition
   ↓
Departmental durable application and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid persistence records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by aggregate revision or owner commit sequence, then operation ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `scope_id`, `operation_id`, `aggregate_id`, `revision`, `commit_receipt`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Durable recovery and migration (NotRun). Inject a lost reply after the Departmental local commit and restart: same operation+intent returns the existing ID, changed intent conflicts and no second mutation occurs. Inject missing downstream receipt after request dispatch: remain OutcomeUnknown until lookup; no statement of rejection or posting. Migrate snapshots with equal counts but one reassigned stable identity; block activation. Revoked permission stops a resumed pageable read without changing the saved snapshot. For this module, compare closure over `consistency.rs`, `historical_snapshot_reference.rs`, `idempotency_records.rs`, `operation_state.rs`, `pagination.rs`, `revision_control.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
