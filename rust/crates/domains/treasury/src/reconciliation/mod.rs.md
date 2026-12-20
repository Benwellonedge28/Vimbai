<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `bank_balance_reconciliation.rs`, `cash_position_reconciliation.rs`, `discrepancy_resolution.rs`, `funding_reconciliation.rs`, `investment_reference_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `liability_reference_reconciliation.rs`, `physical_cash_reconciliation.rs`, `transfer_reconciliation.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 1051.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Reported internal effect, posted Accounting result and independently verified external settlement are separate. Resume using original operation and same scope. Offline/relay ACK remains provisional; never repeat a qualified business effect. Expose declared child interfaces: `bank_balance_reconciliation.rs`, `cash_position_reconciliation.rs`, `discrepancy_resolution.rs`, `funding_reconciliation.rs`, `investment_reference_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `liability_reference_reconciliation.rs`, `physical_cash_reconciliation.rs`, `settlement_reconciliation.rs`, `transfer_reconciliation.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `bank_balance_reconciliation.rs`, `cash_position_reconciliation.rs`, `discrepancy_resolution.rs`, `funding_reconciliation.rs`, `investment_reference_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `liability_reference_reconciliation.rs`, `physical_cash_reconciliation.rs`, `transfer_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified source facts and original operation evidence
   ↓
Src Reconciliation module boundary
   ↓
reconciled Treasury views and owner receipts
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `ReceiptMissing`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `PolicyEdition`, `CommitSequence`, `Status`, `Currency`, `Fence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A recorded internal movement updates a fixture's scoped accounts but its receipt response is lost. Reconcile original operation once; no bank transfer occurred and no second cash record is created. In a synthetic composition fixture, import each previously qualified child (`bank_balance_reconciliation.rs`, `cash_position_reconciliation.rs`, `discrepancy_resolution.rs`, `funding_reconciliation.rs`, `investment_reference_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `liability_reference_reconciliation.rs`, `physical_cash_reconciliation.rs`, `transfer_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
