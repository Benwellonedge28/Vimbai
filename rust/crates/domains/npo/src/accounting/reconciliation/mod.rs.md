<!-- Src Accounting Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `donation_reconciliation.rs`, `endowment_reconciliation.rs`, `fund_reconciliation.rs`, `grant_reconciliation.rs`, `reconciliation_evidence.rs`, `restriction_reconciliation.rs`. The pinned owner design declares `src/accounting/reconciliation/mod.rs` at line 1665.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A donation receipt is not a posting receipt; Accounting judges financial meaning and Ledger Services confirms commits. Keep allocations traceable by purpose without duplicate debit or credit. Expose the mapped local interfaces: `donation_reconciliation.rs`, `endowment_reconciliation.rs`, `fund_reconciliation.rs`, `grant_reconciliation.rs`, `reconciliation_evidence.rs`, `restriction_reconciliation.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `donation_reconciliation.rs`, `endowment_reconciliation.rs`, `fund_reconciliation.rs`, `grant_reconciliation.rs`, `reconciliation_evidence.rs`, `restriction_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified restricted-fund facts and durable owner evidence
   ↓
Src Accounting Reconciliation module boundary
   ↓
Accounting recognition and Ledger Services receipt lookup
~~~

# Scalability

No semantic limit is imposed on eligible accounting / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnconfirmed`, `PostingUnknown`, `DuplicateSourceFact`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fund_id`, `economic_event_ref`, `source_evidence_ref`, `recognition_ref`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Receipt USD30 and recognition pending do not increase posted ledgers; after a lost posting reply verify original operation before any retry and show exactly one confirmed result. In a synthetic composition fixture, import each previously qualified child (`donation_reconciliation.rs`, `endowment_reconciliation.rs`, `fund_reconciliation.rs`, `grant_reconciliation.rs`, `reconciliation_evidence.rs`, `restriction_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
