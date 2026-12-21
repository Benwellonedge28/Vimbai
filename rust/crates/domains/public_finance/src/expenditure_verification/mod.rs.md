<!-- Src Expenditure Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_officer_certification.rs`, `contract_reference.rs`, `delivery_acceptance_reference.rs`, `duplicate_expenditure_check.rs`, `expenditure_certification.rs`, `goods_receipt_reference.rs`, `invoice_reference.rs`, `service_completion_reference.rs`, `settlement_authorisation_reference.rs`, `verification.rs`. The pinned owner design declares `src/expenditure_verification/mod.rs` at line 1319.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate budget authority, reservation, commitment, independently accepted goods, approved claim, recognized expense, payment observation and durable posting. Require a verified policy exception for movements beyond qualified commitment. Do not duplicate Budgeting's balance or issue settlement. Expose these declared child interfaces: `accounting_officer_certification.rs`, `contract_reference.rs`, `delivery_acceptance_reference.rs`, `duplicate_expenditure_check.rs`, `expenditure_certification.rs`, `goods_receipt_reference.rs`, `invoice_reference.rs`, `service_completion_reference.rs`, `settlement_authorisation_reference.rs`, `verification.rs`, `verification_requirement.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `accounting_officer_certification.rs`, `contract_reference.rs`, `delivery_acceptance_reference.rs`, `duplicate_expenditure_check.rs`, `expenditure_certification.rs`, `goods_receipt_reference.rs`, `invoice_reference.rs`, `service_completion_reference.rs`, `settlement_authorisation_reference.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped obligation and Budgeting reserve evidence
   ↓
Src Expenditure Verification interface composition
   ↓
verified public expenditure decisions
~~~

# Scalability

No semantic limit is imposed on eligible expenditure verification module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `Overcommitment`, `AuthorityRevoked`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `ExpectedRevision`, `AppropriationId`, `ReservationId`, `ExactAmount`, `Currency`, `AccountingReceipt`, `ExternalSettlementRef`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. With USD 100 authority and USD 70 already committed, a new USD 40 reservation is declined. For an eligible USD 30 spend drawn from the initial commitment, proposed outcome moves USD 30 from committed to spent; availability remains USD 30. Retry changes neither amount. For this module, compare closure over `accounting_officer_certification.rs`, `contract_reference.rs`, `delivery_acceptance_reference.rs`, `duplicate_expenditure_check.rs`, `expenditure_certification.rs`, `goods_receipt_reference.rs`, `invoice_reference.rs`, `service_completion_reference.rs`, `settlement_authorisation_reference.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
