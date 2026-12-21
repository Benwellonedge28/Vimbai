# Ownership

This file owns the legacy roles contract for Tenancy `migration`. The planned target `src/migration/legacy_roles.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1422.

Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 1422; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For legacy roles, bind the migration record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: Historical role labels retain original assignment reference and edition separately from current scoped assessment; a matching new label cannot imply identical rights.

# Integration

```text
legacy crosswalk and original scoped operation evidence
   ↓
legacy roles
   ↓
Tenancy lifecycle and migration owners
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible legacy roles work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock legacy Clerk and current Clerk with distinct role IDs, no mapping result. Preserve labels and IDs separately, no assigned rights inferred.

Apply [T04](../../TENANCY-ACCEPTANCE-167.md#t04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
