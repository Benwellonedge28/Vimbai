<!-- Multilateral Netting Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the multilateral netting binding contract for Receivables `netting`. The pinned owner design declares `src/netting/multilateral_netting_binding.rs` at line 1702.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

External receipt, approved application, balance movement and posting are independent. Conserve receipt as applied plus unapplied per currency; operations reference original allocation/credit on reversal. No duplicate application or forced cross-currency matching. Carry multilateral netting binding with the exact named netting record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified receipts and approved allocation request
   ↓
Multilateral Netting Binding evidence boundary
   ↓
receivables movement and independent Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible multilateral netting binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AlreadyApplied`, `AllocationExceedsBalance`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReceiptId`, `OpenItemId`, `AllocationId`, `SourceParty`, `Currency`, `Applied`, `Unapplied`, `Revision`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once. At the multilateral netting binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry multilateral netting binding with the exact named netting record, original scope and owner status. Compare the independent source result, not an inferred write.
