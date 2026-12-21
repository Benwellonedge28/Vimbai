# Ownership

This file owns the bilateral netting contract for Receivables `netting`. The planned target `src/netting/bilateral_netting.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 1701.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

External receipt, approved application, balance movement and posting are independent. Conserve receipt as applied plus unapplied per currency; operations reference original allocation/credit on reversal. No duplicate application or forced cross-currency matching. Carry bilateral netting with the exact named netting record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Present proposed bilateral grouping and independently evidenced outcomes separately, without applying balances.

# Integration

```text
qualified receipts and approved allocation request
   ↓
bilateral netting
   ↓
receivables movement and independent Accounting intake
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible bilateral netting work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AlreadyApplied`, `AllocationExceedsBalance`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReceiptId`, `OpenItemId`, `AllocationId`, `SourceParty`, `Currency`, `Applied`, `Unapplied`, `Revision`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An exact USD30 proposed offset for two USD50 obligations leaves both unchanged until applied evidence exists.

Apply [B](../../RECEIVABLES-ACCEPTANCE-158.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
