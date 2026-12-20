<!-- Src Commitments interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `budget_commitment.rs`, `budget_reservation.rs`, `commitment_amendment.rs`, `commitment_amount.rs`, `commitment_expiry.rs`, `commitment_history.rs`, `commitment_liquidation.rs`, `commitment_reference.rs`, `commitment_release.rs`, `commitment_schedule.rs`, `commitment_source.rs`, `commitment_status.rs`, `contract_reference.rs`, `encumbrance.rs`, `encumbrance_creation.rs`, `encumbrance_history.rs`, `encumbrance_liquidation.rs`, `encumbrance_policy.rs`, `encumbrance_release.rs`, `partial_commitment.rs`, `purchase_order_reference.rs`, `reservation_amount.rs`, `reservation_authority.rs`, `reservation_confirmation.rs`, `reservation_conversion.rs`, `reservation_expiry.rs`, `reservation_history.rs`, `reservation_release.rs`, `reservation_request.rs`. The pinned owner design declares `src/commitments/mod.rs` at line 1369.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Expose declared child interfaces: `budget_commitment.rs`, `budget_reservation.rs`, `commitment_amendment.rs`, `commitment_amount.rs`, `commitment_expiry.rs`, `commitment_history.rs`, `commitment_liquidation.rs`, `commitment_reference.rs`, `commitment_release.rs`, `commitment_schedule.rs`, `commitment_source.rs`, `commitment_status.rs`, `contract_reference.rs`, `encumbrance.rs`, `encumbrance_creation.rs`, `encumbrance_history.rs`, `encumbrance_liquidation.rs`, `encumbrance_policy.rs`, `encumbrance_release.rs`, `partial_commitment.rs`, `purchase_order_reference.rs`, `reservation_amount.rs`, `reservation_authority.rs`, `reservation_confirmation.rs`, `reservation_conversion.rs`, `reservation_expiry.rs`, `reservation_history.rs`, `reservation_release.rs`, `reservation_request.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `budget_commitment.rs`, `budget_reservation.rs`, `commitment_amendment.rs`, `commitment_amount.rs`, `commitment_expiry.rs`, `commitment_history.rs`, `commitment_liquidation.rs`, `commitment_reference.rs`, `commitment_release.rs`, `commitment_schedule.rs`, `commitment_source.rs`, `commitment_status.rs`, `contract_reference.rs`, `encumbrance.rs`, `encumbrance_creation.rs`, `encumbrance_history.rs`, `encumbrance_liquidation.rs`, `encumbrance_policy.rs`, `encumbrance_release.rs`, `partial_commitment.rs`, `purchase_order_reference.rs`, `reservation_amount.rs`, `reservation_authority.rs`, `reservation_confirmation.rs`, `reservation_conversion.rs`, `reservation_expiry.rs`, `reservation_history.rs`, `reservation_release.rs`, `reservation_request.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Src Commitments interface composition
   ↓
Budgeting durable quantitative controls
~~~

# Scalability

No semantic limit is imposed on eligible commitments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. For this module, compare closure over `budget_commitment.rs`, `budget_reservation.rs`, `commitment_amendment.rs`, `commitment_amount.rs`, `commitment_expiry.rs`, `commitment_history.rs`, `commitment_liquidation.rs`, `commitment_reference.rs`, `commitment_release.rs`, `commitment_schedule.rs`, `commitment_source.rs`, `commitment_status.rs`, `contract_reference.rs`, `encumbrance.rs`, `encumbrance_creation.rs`, `encumbrance_history.rs`, `encumbrance_liquidation.rs`, `encumbrance_policy.rs`, `encumbrance_release.rs`, `partial_commitment.rs`, `purchase_order_reference.rs`, `reservation_amount.rs`, `reservation_authority.rs`, `reservation_confirmation.rs`, `reservation_conversion.rs`, `reservation_expiry.rs`, `reservation_history.rs`, `reservation_release.rs`, `reservation_request.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
