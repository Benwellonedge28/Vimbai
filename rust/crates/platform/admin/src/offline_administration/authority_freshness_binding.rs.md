# Ownership

This file owns the authority freshness binding contract for Admin `offline_administration`. The planned target `src/offline_administration/authority_freshness_binding.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2279.

Exact planned placement: [pinned master](../../ADMIN-DESIGN.md) at source line 2279; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For authority freshness binding, use current scoped owner evidence. Input-provided labels are not verified claims, and health, commercial access and technical visibility cannot create grants.

Reconciliation rule: Offline administrative metadata retains last known owner decision edition and stated validity separately from current permission; unavailable current evidence stays unresolved.

# Integration

```text
approved change manifest and durable per-object outcomes
   ↓
authority freshness binding
   ↓
safe recovery and verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible authority freshness binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock prior decision D through June 2, read as of June 5 no update. Display D historical and current permission unknown; no protected data.

Apply [A06](../../ADMIN-ACCEPTANCE-174.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
