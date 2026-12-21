# Ownership

This file owns the retry requirement contract for Gateway `retry`. The planned target `src/retry/retry_requirement.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1608.

Exact repository placement verified against pinned master line 1608; planned design only, not implementation evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For retry requirement, carry the same scoped original operation and durable checkpoint. Refuse altered revision, stale authority or unsafe replay, and distinguish timeout from known failure.

Reconciliation rule: A retry requirement descriptor reports original operation outcome grade without directing another operation.

# Integration

```text
original scoped operation and verified effect status
   ↓
retry requirement
   ↓
read-only outcome lookup and restart
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible retry requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic records share a timeout label but one has an independently confirmed outcome while the other remains unknown; distinguish their grades.

Apply [G04](../../GATEWAY-ACCEPTANCE-174.md#g04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
