<!-- Src Customer Credits module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named customer credits module interfaces, including `advance_receipt.rs`, `credit_application.rs`, `credit_balance_binding.rs`, `credit_expiry_policy_binding.rs`, `credit_reconciliation.rs`, `customer_credit_reference.rs`, `customer_deposit.rs`, `overpayment.rs`, `unapplied_receipt.rs`. The pinned owner design declares `src/customer_credits/mod.rs` at line 1067.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

External receipt, approved application, balance movement and posting are independent. Conserve receipt as applied plus unapplied per currency; operations reference original allocation/credit on reversal. No duplicate application or forced cross-currency matching. Expose declared child interfaces: `advance_receipt.rs`, `credit_application.rs`, `credit_balance_binding.rs`, `credit_expiry_policy_binding.rs`, `credit_reconciliation.rs`, `credit_transfer.rs`, `customer_credit_reference.rs`, `customer_deposit.rs`, `overpayment.rs`, `refund_authority_binding.rs`, `refund_confirmation_binding.rs`, `refund_request.rs`, `unapplied_receipt.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `advance_receipt.rs`, `credit_application.rs`, `credit_balance_binding.rs`, `credit_expiry_policy_binding.rs`, `credit_reconciliation.rs`, `customer_credit_reference.rs`, `customer_deposit.rs`, `overpayment.rs`, `unapplied_receipt.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified receipts and approved allocation request
   ↓
Src Customer Credits module boundary
   ↓
receivables movement and independent Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible customer credits module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AlreadyApplied`, `AllocationExceedsBalance`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReceiptId`, `OpenItemId`, `AllocationId`, `SourceParty`, `Currency`, `Applied`, `Unapplied`, `Revision`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once. In a synthetic composition fixture, import each previously qualified child (`advance_receipt.rs`, `credit_application.rs`, `credit_balance_binding.rs`, `credit_expiry_policy_binding.rs`, `credit_reconciliation.rs`, `customer_credit_reference.rs`, `customer_deposit.rs`, `overpayment.rs`, `unapplied_receipt.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
