<!-- Src Accounting Facts interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `conditional_funding_fact.rs`, `contribution_fact.rs`, `endowment_return_fact.rs`, `fund_expenditure_fact.rs`, `in_kind_contribution_fact.rs`, `pledge_fact.rs`, `restriction_release_fact.rs`. The pinned owner design declares `src/accounting/facts/mod.rs` at line 1642.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A donation receipt is not a posting receipt; Accounting judges financial meaning and Ledger Services confirms commits. Keep allocations traceable by purpose without duplicate debit or credit. Expose the mapped local interfaces: `conditional_funding_fact.rs`, `contribution_fact.rs`, `endowment_return_fact.rs`, `fund_expenditure_fact.rs`, `grant_award_fact.rs`, `grant_receipt_fact.rs`, `grant_refund_fact.rs`, `in_kind_contribution_fact.rs`, `outgoing_grant_fact.rs`, `pledge_fact.rs`, `restriction_release_fact.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `conditional_funding_fact.rs`, `contribution_fact.rs`, `endowment_return_fact.rs`, `fund_expenditure_fact.rs`, `in_kind_contribution_fact.rs`, `pledge_fact.rs`, `restriction_release_fact.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified restricted-fund facts and durable owner evidence
   ↓
Src Accounting Facts interface composition
   ↓
Accounting recognition and Ledger Services receipt lookup
~~~

# Scalability

No semantic limit is imposed on eligible accounting / facts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnconfirmed`, `PostingUnknown`, `DuplicateSourceFact`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fund_id`, `economic_event_ref`, `source_evidence_ref`, `recognition_ref`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Receipt USD30 and recognition pending do not increase posted ledgers; after a lost posting reply verify original operation before any retry and show exactly one confirmed result. For this module, compare closure over `conditional_funding_fact.rs`, `contribution_fact.rs`, `endowment_return_fact.rs`, `fund_expenditure_fact.rs`, `in_kind_contribution_fact.rs`, `pledge_fact.rs`, `restriction_release_fact.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
