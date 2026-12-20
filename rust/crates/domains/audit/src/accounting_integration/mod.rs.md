<!-- Src Accounting Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `account_reference.rs`, `accounting_adjustment_reference.rs`, `accounting_dataset_contract.rs`, `accounting_estimate_reference.rs`, `accounting_evidence.rs`, `accounting_framework_reference.rs`, `accounting_policy_reference.rs`, `balance_reference.rs`, `consolidation_reference.rs`, `financial_statement_reference.rs`, `proposed_adjustment_request.rs`, `restatement_reference.rs`, `trial_balance_reference.rs`. The pinned owner design declares `src/accounting_integration/mod.rs` at line 3024.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Reconcile original qualified source identity, account and exact currency/amount. Assess evidence, not perform recognition, issue postings or change a prior report. A forecast or proposed adjustment is not a posted correction. Expose only the mapped child interfaces from this root: `account_reference.rs`, `accounting_adjustment_reference.rs`, `accounting_dataset_contract.rs`, `accounting_estimate_reference.rs`, `accounting_evidence.rs`, `accounting_framework_reference.rs`, `accounting_policy_reference.rs`, `balance_reference.rs`, `consolidation_reference.rs`, `financial_statement_reference.rs`, `proposed_adjustment_request.rs`, `restatement_reference.rs`, `trial_balance_reference.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `account_reference.rs`, `accounting_adjustment_reference.rs`, `accounting_dataset_contract.rs`, `accounting_estimate_reference.rs`, `accounting_evidence.rs`, `accounting_framework_reference.rs`, `accounting_policy_reference.rs`, `balance_reference.rs`, `consolidation_reference.rs`, `financial_statement_reference.rs`, `proposed_adjustment_request.rs`, `restatement_reference.rs`, `trial_balance_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting, Ledger Services and financial evidence owners
   ↓
Src Accounting Integration interface composition
   ↓
financial assurance review
~~~

# Scalability

No semantic limit is imposed on eligible accounting integration module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReceiptMissing`, `UnreconciledEvidence`, `UnknownCutoff`, `UnverifiedAdjustment`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `OwnerRef`, `LedgerReceiptRef`, `StatementEdition`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two USD 100 journal references balance but are swapped between two accounts. Amounts agree but assertion fails; an approved adjustment without independent posting evidence is unposted. For this module, compare closure over `account_reference.rs`, `accounting_adjustment_reference.rs`, `accounting_dataset_contract.rs`, `accounting_estimate_reference.rs`, `accounting_evidence.rs`, `accounting_framework_reference.rs`, `accounting_policy_reference.rs`, `balance_reference.rs`, `consolidation_reference.rs`, `financial_statement_reference.rs`, `proposed_adjustment_request.rs`, `restatement_reference.rs`, `trial_balance_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
