<!-- Src Self Service interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authorised_profile_update.rs`, `balance_confirmation_request.rs`, `invoice_history_view.rs`, `outstanding_balance_view.rs`, `payment_evidence_submission.rs`, `payment_schedule_view.rs`, `receipt_history_view.rs`, `statement_request.rs`. The pinned owner design declares `src/self_service/mod.rs` at line 2831.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Expose declared child interfaces: `authorised_profile_update.rs`, `balance_confirmation_request.rs`, `debtor_context.rs`, `dispute_submission.rs`, `invoice_history_view.rs`, `outstanding_balance_view.rs`, `payment_arrangement_request.rs`, `payment_evidence_submission.rs`, `payment_schedule_view.rs`, `receipt_history_view.rs`, `statement_request.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `authorised_profile_update.rs`, `balance_confirmation_request.rs`, `invoice_history_view.rs`, `outstanding_balance_view.rs`, `payment_evidence_submission.rs`, `payment_schedule_view.rs`, `receipt_history_view.rs`, `statement_request.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
Src Self Service interface composition
   ↓
account ageing and supervised collection review
~~~

# Scalability

No semantic limit is imposed on eligible self service module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A debtor promises USD 50 and disputes USD 20 of a USD 100 invoice. Keep USD 100 open with separate promise/dispute labels; no funds, external message or write-off occurs. For this module, compare closure over `authorised_profile_update.rs`, `balance_confirmation_request.rs`, `invoice_history_view.rs`, `outstanding_balance_view.rs`, `payment_evidence_submission.rs`, `payment_schedule_view.rs`, `receipt_history_view.rs`, `statement_request.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
