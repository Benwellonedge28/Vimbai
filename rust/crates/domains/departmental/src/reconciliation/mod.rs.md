<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `allocation_reconciliation.rs`, `asset_assignment_reconciliation.rs`, `budget_reconciliation.rs`, `department_reconciliation.rs`, `discrepancy.rs`, `discrepancy_resolution.rs`, `financial_reference_reconciliation.rs`, `hierarchy_reconciliation.rs`, `internal_charge_reconciliation.rs`, `internal_service_reconciliation.rs`, `management_reconciliation.rs`, `membership_reconciliation.rs`, `resource_reconciliation.rs`, `restructuring_reconciliation.rs`, `verification.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 2719.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `allocation_reconciliation`, `asset_assignment_reconciliation`, `budget_reconciliation`, `department_reconciliation`, `discrepancy`, `discrepancy_resolution`, `financial_reference_reconciliation`, `hierarchy_reconciliation`, `internal_charge_reconciliation`, `internal_service_reconciliation`, `management_reconciliation`, `membership_reconciliation`, `resource_reconciliation`, `restructuring_reconciliation`, `verification`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Expose each previously verified child interface only in its declared role: `allocation_reconciliation.rs`, `asset_assignment_reconciliation.rs`, `budget_reconciliation.rs`, `department_reconciliation.rs`, `discrepancy.rs`, `discrepancy_resolution.rs`, `financial_reference_reconciliation.rs`, `hierarchy_reconciliation.rs`, `internal_charge_reconciliation.rs`, `internal_service_reconciliation.rs`, `management_reconciliation.rs`, `membership_reconciliation.rs`, `resource_reconciliation.rs`, `restructuring_reconciliation.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
Departmental records and independent receipts
   ↓
Src Reconciliation module boundary
   ↓
Departmental discrepancy resolution
~~~

# Scalability

No semantic limit is imposed on valid reconciliation records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by aggregate revision or owner commit sequence, then operation ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `source_ref`, `owner_ref`, `expected_revision`, `discrepancy_kind`, `observed_at`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Durable recovery and migration (NotRun). Inject a lost reply after the Departmental local commit and restart: same operation+intent returns the existing ID, changed intent conflicts and no second mutation occurs. Inject missing downstream receipt after request dispatch: remain OutcomeUnknown until lookup; no statement of rejection or posting. Migrate snapshots with equal counts but one reassigned stable identity; block activation. Revoked permission stops a resumed pageable read without changing the saved snapshot. In a synthetic composition fixture, import each previously qualified child (`allocation_reconciliation.rs`, `asset_assignment_reconciliation.rs`, `budget_reconciliation.rs`, `department_reconciliation.rs`, `discrepancy.rs`, `discrepancy_resolution.rs`, `financial_reference_reconciliation.rs`, `hierarchy_reconciliation.rs`, `internal_charge_reconciliation.rs`, `internal_service_reconciliation.rs`, `management_reconciliation.rs`, `membership_reconciliation.rs`, `resource_reconciliation.rs`, `restructuring_reconciliation.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
