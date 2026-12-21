<!-- Src Financial Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named financial audit module interfaces, including `accounting_framework_reference.rs`, `financial_audit.rs`, `financial_statement_assertions.rs`, `financial_statement_reconciliation.rs`, `financial_statement_reference.rs`, `trial_balance_reference.rs`. The pinned owner design declares `src/financial_audit/mod.rs` at line 1761.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Reconcile original qualified source identity, account and exact currency/amount. Assess evidence, not perform recognition, issue postings or change a prior report. A forecast or proposed adjustment is not a posted correction. Expose only the mapped child interfaces from this root: `accounting_framework_reference.rs`, `cash_flows/`, `disclosures/`, `financial_audit.rs`, `financial_performance/`, `financial_position/`, `financial_statement_assertions.rs`, `financial_statement_reconciliation.rs`, `financial_statement_reference.rs`, `trial_balance_reference.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `accounting_framework_reference.rs`, `financial_audit.rs`, `financial_statement_assertions.rs`, `financial_statement_reconciliation.rs`, `financial_statement_reference.rs`, `trial_balance_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
Accounting, Ledger Services and financial evidence owners
   ↓
Src Financial Audit module boundary
   ↓
financial assurance review
~~~

# Scalability

No semantic limit is imposed on eligible financial audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReceiptMissing`, `UnreconciledEvidence`, `UnknownCutoff`, `UnverifiedAdjustment`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `OwnerRef`, `LedgerReceiptRef`, `StatementEdition`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two USD 100 journal references balance but are swapped between two accounts. Amounts agree but assertion fails; an approved adjustment without independent posting evidence is unposted. In a synthetic composition fixture, import each previously qualified child (`accounting_framework_reference.rs`, `financial_audit.rs`, `financial_statement_assertions.rs`, `financial_statement_reconciliation.rs`, `financial_statement_reference.rs`, `trial_balance_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
