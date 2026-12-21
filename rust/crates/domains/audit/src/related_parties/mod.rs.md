<!-- Src Related Parties interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `completeness_assessment.rs`, `disclosure_assessment.rs`, `related_party_conclusion.rs`, `related_party_reference.rs`, `related_transaction_population.rs`, `relationship_evidence.rs`, `transaction_authorisation.rs`, `unusual_terms_assessment.rs`. The pinned owner design declares `src/related_parties/mod.rs` at line 2360.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Reconcile original qualified source identity, account and exact currency/amount. Assess evidence, not perform recognition, issue postings or change a prior report. A forecast or proposed adjustment is not a posted correction. Expose only the mapped child interfaces from this root: `completeness_assessment.rs`, `disclosure_assessment.rs`, `related_party_conclusion.rs`, `related_party_reference.rs`, `related_transaction_population.rs`, `relationship_evidence.rs`, `transaction_authorisation.rs`, `unusual_terms_assessment.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `completeness_assessment.rs`, `disclosure_assessment.rs`, `related_party_conclusion.rs`, `related_party_reference.rs`, `related_transaction_population.rs`, `relationship_evidence.rs`, `transaction_authorisation.rs`, `unusual_terms_assessment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting, Ledger Services and financial evidence owners
   ↓
Src Related Parties interface composition
   ↓
financial assurance review
~~~

# Scalability

No semantic limit is imposed on eligible related parties module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReceiptMissing`, `UnreconciledEvidence`, `UnknownCutoff`, `UnverifiedAdjustment`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `OwnerRef`, `LedgerReceiptRef`, `StatementEdition`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two USD 100 journal references balance but are swapped between two accounts. Amounts agree but assertion fails; an approved adjustment without independent posting evidence is unposted. For this module, compare closure over `completeness_assessment.rs`, `disclosure_assessment.rs`, `related_party_conclusion.rs`, `related_party_reference.rs`, `related_transaction_population.rs`, `relationship_evidence.rs`, `transaction_authorisation.rs`, `unusual_terms_assessment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
