<!-- Src Allocation Processing module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named processing module interfaces, including `allocation_commit.rs`, `allocation_reservation.rs`, `multiple_item_allocation.rs`, `partial_allocation.rs`, `single_item_allocation.rs`, `unallocated_receipt.rs`. The pinned owner design declares `src/allocation/processing/mod.rs` at line 1000.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

External receipt, approved application, balance movement and posting are independent. Conserve receipt as applied plus unapplied per currency; operations reference original allocation/credit on reversal. No duplicate application or forced cross-currency matching. Expose declared child interfaces: `allocation_commit.rs`, `allocation_reservation.rs`, `cross_currency_allocation.rs`, `multiple_item_allocation.rs`, `partial_allocation.rs`, `single_item_allocation.rs`, `unallocated_receipt.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `allocation_commit.rs`, `allocation_reservation.rs`, `multiple_item_allocation.rs`, `partial_allocation.rs`, `single_item_allocation.rs`, `unallocated_receipt.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified receipts and approved allocation request
   ↓
Src Allocation Processing module boundary
   ↓
receivables movement and independent Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible allocation / processing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AlreadyApplied`, `AllocationExceedsBalance`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReceiptId`, `OpenItemId`, `AllocationId`, `SourceParty`, `Currency`, `Applied`, `Unapplied`, `Revision`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once. In a synthetic composition fixture, import each previously qualified child (`allocation_commit.rs`, `allocation_reservation.rs`, `multiple_item_allocation.rs`, `partial_allocation.rs`, `single_item_allocation.rs`, `unallocated_receipt.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
