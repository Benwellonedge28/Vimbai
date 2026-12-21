# Ownership

This file owns the integration / books module surface contract for Admin `integration/books`. The planned target `src/integration/books/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 2446.

Exact planned placement: [pinned master](../../../ADMIN-DESIGN.md) at source line 2446; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Record factual actor separately from requested-for label. An audit message or request receipt does not prove a deployment, grant or protected operation. No arbitrary payload execution. Expose only the mapped local interfaces: `book_configuration_binding.rs`, `book_operation_binding.rs`, `book_reference.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Book integration metadata facade composes exact Book reference, configuration proposal and operation observation separately without authorizing or applying changes. Direct child contracts: `book_configuration_binding.rs`, `book_operation_binding.rs`, `book_reference.rs`.

# Integration

```text
authenticated actor and immutable result with authorized projection
   ↓
integration / books module surface
   ↓
scoped audit, event bus and review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible integration / books module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActorMismatch`, `AuditEvidenceMissing`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `actor_ref`, `requester_ref`, `original_operation_id`, `receipt_ref`, `redaction_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock B1 linked proposal C3, owner result missing and read denied. Display allowed request metadata only, no Book records or config change.

Apply [A05](../../../ADMIN-ACCEPTANCE-174.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
