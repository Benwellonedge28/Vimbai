<!-- Src Appropriation Control Operations interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `appropriation_commitment.rs`, `appropriation_creation.rs`, `appropriation_expiry.rs`, `appropriation_increase.rs`, `appropriation_reduction.rs`, `appropriation_release.rs`, `appropriation_reservation.rs`, `appropriation_transfer.rs`, `commitment_liquidation.rs`, `expenditure_refund.rs`. The pinned owner design declares `src/appropriation_control/operations/mod.rs` at line 1228.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Expose declared child interfaces: `appropriation_commitment.rs`, `appropriation_creation.rs`, `appropriation_expiry.rs`, `appropriation_increase.rs`, `appropriation_reduction.rs`, `appropriation_release.rs`, `appropriation_reservation.rs`, `appropriation_transfer.rs`, `commitment_liquidation.rs`, `expenditure_refund.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `appropriation_commitment.rs`, `appropriation_creation.rs`, `appropriation_expiry.rs`, `appropriation_increase.rs`, `appropriation_reduction.rs`, `appropriation_release.rs`, `appropriation_reservation.rs`, `appropriation_transfer.rs`, `commitment_liquidation.rs`, `expenditure_refund.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Src Appropriation Control Operations interface composition
   ↓
Budgeting durable quantitative controls
~~~

# Scalability

No semantic limit is imposed on eligible appropriation control / operations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. For this module, compare closure over `appropriation_commitment.rs`, `appropriation_creation.rs`, `appropriation_expiry.rs`, `appropriation_increase.rs`, `appropriation_reduction.rs`, `appropriation_release.rs`, `appropriation_reservation.rs`, `appropriation_transfer.rs`, `commitment_liquidation.rs`, `expenditure_refund.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
