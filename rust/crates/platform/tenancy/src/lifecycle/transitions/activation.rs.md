# Ownership

This file owns the activation contract for Tenancy `lifecycle/transitions`. The planned target `src/lifecycle/transitions/activation.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1001.

Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 1001; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. For activation, bind the lifecycle / transitions record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: Activation observation records the exact tenant or organisation revision and observed status separately from a proposal or Book permission.

# Integration

```text
authorized organisation lifecycle request and stable references
   ↓
activation
   ↓
Tenancy registry and Book scope
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible activation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock O1 rev2 proposed active and owner result absent, rev1 pending current. Display proposal separate and no current active assertion.

Apply [T01](../../../TENANCY-ACCEPTANCE-167.md#t01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
