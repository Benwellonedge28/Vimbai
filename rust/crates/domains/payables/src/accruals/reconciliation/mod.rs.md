<!-- Src Accruals Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `accounting_recognition_binding.rs`, `accrual_application.rs`, `accrual_reconciliation.rs`, `accrual_reversal_binding.rs`, `invoice_arrival.rs`, `residual_accrual.rs`. The pinned owner design declares `src/accruals/reconciliation/mod.rs` at line 1099.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

AP evidence is not Accounting recognition; a verified posting receipt is independent of settlement. Accrual estimates must be distinguished from issued bills, with evidenced reversals and match references preventing duplicate liability. Expose declared child interfaces: `accounting_recognition_binding.rs`, `accrual_application.rs`, `accrual_reconciliation.rs`, `accrual_reversal_binding.rs`, `invoice_arrival.rs`, `residual_accrual.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `accounting_recognition_binding.rs`, `accrual_application.rs`, `accrual_reconciliation.rs`, `accrual_reversal_binding.rs`, `invoice_arrival.rs`, `residual_accrual.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified obligation and independent Accounting/Ledger Services evidence
   ↓
Src Accruals Reconciliation module boundary
   ↓
recognized payable and reconciled control account
~~~

# Scalability

No semantic limit is imposed on eligible accruals / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `ReceiptUnknown`, `DuplicateExposure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `ObligationId`, `RecognitionPolicy`, `JournalIntentRef`, `PostingReceipt`, `ExactAmount`, `Currency`, `ReconciliationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Record a USD 100 qualified accrual and receive an invoice matching the same fact. Correlate it before reversal or replacement so the reporting view never counts USD 200 from one obligation. In a synthetic composition fixture, import each previously qualified child (`accounting_recognition_binding.rs`, `accrual_application.rs`, `accrual_reconciliation.rs`, `accrual_reversal_binding.rs`, `invoice_arrival.rs`, `residual_accrual.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
