<!-- Src Ledger Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `balance_reconciliation.rs`, `hash_chain_verification_reference.rs`, `journal_reference.rs`, `ledger_evidence_manifest.rs`, `ledger_integrity_result.rs`, `ledger_read_contract.rs`, `ledger_snapshot_reference.rs`, `ledger_verification_request.rs`, `ledger_watermark.rs`, `posting_reference.rs`, `reversal_reference.rs`, `transaction_reference.rs`. The pinned owner design declares `src/ledger_integration/mod.rs` at line 3048.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Reconcile original qualified source identity, account and exact currency/amount. Assess evidence, not perform recognition, issue postings or change a prior report. A forecast or proposed adjustment is not a posted correction. Expose only the mapped child interfaces from this root: `balance_reconciliation.rs`, `hash_chain_verification_reference.rs`, `journal_reference.rs`, `ledger_evidence_manifest.rs`, `ledger_integrity_result.rs`, `ledger_read_contract.rs`, `ledger_snapshot_reference.rs`, `ledger_verification_request.rs`, `ledger_watermark.rs`, `posting_reference.rs`, `reversal_reference.rs`, `transaction_reference.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `balance_reconciliation.rs`, `hash_chain_verification_reference.rs`, `journal_reference.rs`, `ledger_evidence_manifest.rs`, `ledger_integrity_result.rs`, `ledger_read_contract.rs`, `ledger_snapshot_reference.rs`, `ledger_verification_request.rs`, `ledger_watermark.rs`, `posting_reference.rs`, `reversal_reference.rs`, `transaction_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting, Ledger Services and financial evidence owners
   ↓
Src Ledger Integration interface composition
   ↓
financial assurance review
~~~

# Scalability

No semantic limit is imposed on eligible ledger integration module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReceiptMissing`, `UnreconciledEvidence`, `UnknownCutoff`, `UnverifiedAdjustment`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `OwnerRef`, `LedgerReceiptRef`, `StatementEdition`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two USD 100 journal references balance but are swapped between two accounts. Amounts agree but assertion fails; an approved adjustment without independent posting evidence is unposted. For this module, compare closure over `balance_reconciliation.rs`, `hash_chain_verification_reference.rs`, `journal_reference.rs`, `ledger_evidence_manifest.rs`, `ledger_integrity_result.rs`, `ledger_read_contract.rs`, `ledger_snapshot_reference.rs`, `ledger_verification_request.rs`, `ledger_watermark.rs`, `posting_reference.rs`, `reversal_reference.rs`, `transaction_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
