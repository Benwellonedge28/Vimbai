# Ownership

This file owns the cached authority binding contract for Payables `offline`. The planned target `src/offline/cached_authority_binding.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at pinned source line 2131.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. Qualify cached authority binding against current grant and approved purpose. Denied scopes expose no credentials, protected merchant/party information or existence signals.

Cached approval is historical evidence only. On reconnect validate exact original Book/intent and current owner approval before promoting a provisional record; an unknown result resolves by original key.

# Integration

```text
original operation and authoritative line/snapshot evidence
   ↓
cached authority binding
   ↓
recovered observations and safe migration
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible cached authority binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Capture pending synthetic bill D1 under approved revision R1 offline, later revoke R1 at owner. Reconnect and retain the provisional audit record without activating the bill or replaying under another ID.

Original acceptance context: Apply [J](../../PAYABLES-ACCEPTANCE-159.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
