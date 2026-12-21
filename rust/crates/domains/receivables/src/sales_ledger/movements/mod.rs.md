<!-- Src Sales Ledger Movements interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_movement.rs`, `credit_note_movement.rs`, `debit_note_movement.rs`, `invoice_movement.rs`, `receipt_movement.rs`. The pinned owner design declares `src/sales_ledger/movements/mod.rs` at line 842.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

External receipt, approved application, balance movement and posting are independent. Conserve receipt as applied plus unapplied per currency; operations reference original allocation/credit on reversal. No duplicate application or forced cross-currency matching. Expose declared child interfaces: `adjustment_movement.rs`, `credit_note_movement.rs`, `debit_note_movement.rs`, `discount_movement.rs`, `invoice_movement.rs`, `receipt_movement.rs`, `recovery_movement.rs`, `refund_movement.rs`, `reversal_movement.rs`, `write_off_movement.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `adjustment_movement.rs`, `credit_note_movement.rs`, `debit_note_movement.rs`, `invoice_movement.rs`, `receipt_movement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified receipts and approved allocation request
   ↓
Src Sales Ledger Movements interface composition
   ↓
receivables movement and independent Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible sales ledger / movements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AlreadyApplied`, `AllocationExceedsBalance`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReceiptId`, `OpenItemId`, `AllocationId`, `SourceParty`, `Currency`, `Applied`, `Unapplied`, `Revision`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once. For this module, compare closure over `adjustment_movement.rs`, `credit_note_movement.rs`, `debit_note_movement.rs`, `invoice_movement.rs`, `receipt_movement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
