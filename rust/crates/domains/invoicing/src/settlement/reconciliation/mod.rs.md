<!-- Src Settlement Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `accounting_reference.rs`, `conflicting_settlement.rs`, `payment_evidence_binding.rs`, `reconciliation_result.rs`, `uncertain_outcome.rs`, `unmatched_payment.rs`. The pinned owner design declares `src/settlement/reconciliation/mod.rs` at line 1262.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Observation, external settlement, application, updated invoice status and durable posting must track separate evidence. Preserve applied plus unapplied amount and original identity; overpayment is classified separately under approved policy; no collecting or charging. Expose declared child interfaces: `accounting_reference.rs`, `conflicting_settlement.rs`, `payment_evidence_binding.rs`, `reconciliation_result.rs`, `uncertain_outcome.rs`, `unmatched_payment.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `accounting_reference.rs`, `conflicting_settlement.rs`, `payment_evidence_binding.rs`, `reconciliation_result.rs`, `uncertain_outcome.rs`, `unmatched_payment.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified observed receipts, actual allocation and independent Accounting evidence
   ↓
Src Settlement Reconciliation module boundary
   ↓
invoice subledger and posting review
~~~

# Scalability

No semantic limit is imposed on eligible settlement / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AllocationConflict`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `ReceiptId`, `ApplicationId`, `OperationId`, `Currency`, `Applied`, `Unapplied`, `PostingReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 issued and USD 30 observed: restore original decision after reply loss. Without independently qualified application still USD 100 due; after application USD 70, journal not posted until owner receipt. In a synthetic composition fixture, import each previously qualified child (`accounting_reference.rs`, `conflicting_settlement.rs`, `payment_evidence_binding.rs`, `reconciliation_result.rs`, `uncertain_outcome.rs`, `unmatched_payment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
