# Ownership

This file owns the federation module surface contract for Human Resources `federation`. Planned target `src/federation/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3340. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Expose these declared child interfaces: `cross_organisation_evidence.rs`, `employer_reference.rs`, `external_authority.rs`, `external_employment_reference.rs`, `external_worker_reference.rs`, `participant_reference.rs`, `reconciliation.rs`, `secondment_agreement_reference.rs`, `selective_disclosure.rs`, `shared_workforce_reference.rs`, `trust_evidence.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Federated administrative reporting retains the originating organizational record references, with no inference of authority from coincident labels.

# Integration

```text
original scoped employment operation and qualified source events
   ↓
federation module surface
   ↓
durable HR record and authorized projection
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible federation module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two fictional organizations publish assignment labels A but different scoped identifiers; the projection retains two separate identifiers and no assignment is created.

Apply [R](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#r) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
