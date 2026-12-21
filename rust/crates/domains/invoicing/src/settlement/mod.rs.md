<!-- Src Settlement interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `settlement.rs`, `settlement_evidence.rs`, `settlement_reference.rs`, `settlement_status.rs`. The pinned owner design declares `src/settlement/mod.rs` at line 1218.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Observation, external settlement, application, updated invoice status and durable posting must track separate evidence. Preserve applied plus unapplied amount and original identity; overpayment is classified separately under approved policy; no collecting or charging. Expose declared child interfaces: `adjustments/`, `allocation/`, `balances/`, `reconciliation/`, `recording/`, `settlement.rs`, `settlement_evidence.rs`, `settlement_reference.rs`, `settlement_status.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `settlement.rs`, `settlement_evidence.rs`, `settlement_reference.rs`, `settlement_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified observed receipts, actual allocation and independent Accounting evidence
   ↓
Src Settlement interface composition
   ↓
invoice subledger and posting review
~~~

# Scalability

No semantic limit is imposed on eligible settlement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AllocationConflict`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `ReceiptId`, `ApplicationId`, `OperationId`, `Currency`, `Applied`, `Unapplied`, `PostingReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 issued and USD 30 observed: restore original decision after reply loss. Without independently qualified application still USD 100 due; after application USD 70, journal not posted until owner receipt. For this module, compare closure over `settlement.rs`, `settlement_evidence.rs`, `settlement_reference.rs`, `settlement_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
