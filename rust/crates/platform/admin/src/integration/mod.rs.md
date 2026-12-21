# Ownership

This file owns the integration module surface contract for Admin `integration`. The planned target `src/integration/mod.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2421.

Exact repository placement verified against [pinned master](../../ADMIN-DESIGN.md) line 2421 for `rust/crates/platform/admin/src/integration/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Record factual actor separately from requested-for label. An audit message or request receipt does not prove a deployment, grant or protected operation. No arbitrary payload execution. Expose only the mapped local interfaces: `access_control/`, `application/`, `audit/`, `automation/`, `books/`, `documents/`, `identity/`, `monetisation/`, `notifications/`, `offline_sync/`, `runtime/`, `security/`, `tenancy/`, `workflow/`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Owner-local integration facade is a declaration of existing integration families and opaque references; importing emits no job, action, authority or service effect.

Exact direct planned child contracts: `access_control/mod.rs.md`, `application/mod.rs.md`, `audit/mod.rs.md`, `automation/mod.rs.md`, `books/mod.rs.md`, `documents/mod.rs.md`, `identity/mod.rs.md`, `monetisation/mod.rs.md`, `notifications/mod.rs.md`, `offline_sync/mod.rs.md`, `runtime/mod.rs.md`, `security/mod.rs.md`, `tenancy/mod.rs.md`, `workflow/mod.rs.md`.

# Integration

```text
authenticated actor and immutable result with authorized projection
   ↓
integration module surface
   ↓
scoped audit, event bus and review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActorMismatch`, `AuditEvidenceMissing`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `actor_ref`, `requester_ref`, `original_operation_id`, `receipt_ref`, `redaction_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic integration inventory contains two descriptors with the same display label but different provider editions; the facade lists them distinctly and reports both runtime outcomes as unknown.

Case trace: [a05](../../ADMIN-ACCEPTANCE-174.md#a05).

Apply [A05](../../ADMIN-ACCEPTANCE-174.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
