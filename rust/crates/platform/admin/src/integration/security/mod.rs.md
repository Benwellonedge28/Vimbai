# Ownership

This file owns the integration / security module surface contract for Admin `integration/security`. The planned target `src/integration/security/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 2434.

Exact planned placement: [pinned master](../../../ADMIN-DESIGN.md) at source line 2434; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Record factual actor separately from requested-for label. An audit message or request receipt does not prove a deployment, grant or protected operation. No arbitrary payload execution. Expose only the mapped local interfaces: `approval_reference.rs`, `protective_decision_binding.rs`, `security_evidence_binding.rs`, `security_requirement_binding.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Administrative security metadata facade composes approval reference, protection decision, evidence and requirement references without issuing an authority grant or exposing credentials. Direct child contracts: `approval_reference.rs`, `protective_decision_binding.rs`, `security_evidence_binding.rs`, `security_requirement_binding.rs`.

# Integration

```text
authenticated actor and immutable result with authorized projection
   ↓
integration / security module surface
   ↓
scoped audit, event bus and review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible integration / security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActorMismatch`, `AuditEvidenceMissing`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `actor_ref`, `requester_ref`, `original_operation_id`, `receipt_ref`, `redaction_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock proposal P2 has approval history for P1 and owner decision absent. Display historical approval and unresolved current evidence, no protected data.

Apply [A05](../../../ADMIN-ACCEPTANCE-174.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
