# Ownership

This file owns the provisioning checkpoint contract for Tenancy `provisioning`. The planned target `src/provisioning/provisioning_checkpoint.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1031.

Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 1031; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. For provisioning checkpoint, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting.

Reconciliation rule: Provisioning checkpoint metadata records last independently observed proposal stage and unresolved remaining records without marking complete from partial evidence.

# Integration

```text
authorized organisation lifecycle request and stable references
   ↓
provisioning checkpoint
   ↓
Tenancy registry and Book scope
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible provisioning checkpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock group P has tenant descriptor receipt but membership outcome absent. Report tenant observed and membership unresolved, no further provisioning.

Apply [T01](../../TENANCY-ACCEPTANCE-167.md#t01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
