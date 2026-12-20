<!-- Src Disputes Resolution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `appeal_binding.rs`, `collection_hold.rs`, `credit_adjustment_binding.rs`, `dispute_rejection.rs`, `dispute_review.rs`, `partial_resolution.rs`, `resolution_history.rs`, `settlement_agreement.rs`. The pinned owner design declares `src/disputes/resolution/mod.rs` at line 1507.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Expose declared child interfaces: `appeal_binding.rs`, `collection_hold.rs`, `credit_adjustment_binding.rs`, `dispute_rejection.rs`, `dispute_review.rs`, `partial_resolution.rs`, `resolution_history.rs`, `settlement_agreement.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `appeal_binding.rs`, `collection_hold.rs`, `credit_adjustment_binding.rs`, `dispute_rejection.rs`, `dispute_review.rs`, `partial_resolution.rs`, `resolution_history.rs`, `settlement_agreement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
Src Disputes Resolution interface composition
   ↓
account ageing and supervised collection review
~~~

# Scalability

No semantic limit is imposed on eligible disputes / resolution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A debtor promises USD 50 and disputes USD 20 of a USD 100 invoice. Keep USD 100 open with separate promise/dispute labels; no funds, external message or write-off occurs. For this module, compare closure over `appeal_binding.rs`, `collection_hold.rs`, `credit_adjustment_binding.rs`, `dispute_rejection.rs`, `dispute_review.rs`, `partial_resolution.rs`, `resolution_history.rs`, `settlement_agreement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
