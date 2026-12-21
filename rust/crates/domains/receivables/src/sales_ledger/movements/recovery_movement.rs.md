# Ownership

This file owns the recovery movement contract for Receivables `sales_ledger/movements`. The planned target `src/sales_ledger/movements/recovery_movement.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 850.

Exact repository placement verified against [pinned master](../../../RECEIVABLES-DESIGN.md) line 850 for `rust/crates/domains/receivables/src/sales_ledger/movements/recovery_movement.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

External receipt, approved application, balance movement and posting are independent. Conserve receipt as applied plus unapplied per currency; operations reference original allocation/credit on reversal. No duplicate application or forced cross-currency matching. For recovery movement, compare original scoped operation and immutable payload, then reconcile actual persisted effects before retry. Timeout and request acceptance cannot certify completion.

Reconciliation rule: recovery movement descriptor links original recovery record and source allocation evidence without inferring receipt or posting

# Integration

```text
qualified receipts and approved allocation request
   ↓
recovery movement
   ↓
receivables movement and independent Accounting intake
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible recovery movement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AlreadyApplied`, `AllocationExceedsBalance`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReceiptId`, `OpenItemId`, `AllocationId`, `SourceParty`, `Currency`, `Applied`, `Unapplied`, `Revision`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Recovery record R1 and external receipt R2 have equal amounts but distinct original references; output remains unmatched, without owner effect.

Case trace: [b](../../../RECEIVABLES-ACCEPTANCE-158.md#b).

Apply [B](../../../RECEIVABLES-ACCEPTANCE-158.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
