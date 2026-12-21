<!-- Src Offline interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authority_expiry.rs`, `cached_appropriation_authority.rs`, `cached_fiscal_context.rs`, `capabilities.rs`, `delegated_authority.rs`, `delegated_spending_envelope.rs`, `local_authority.rs`, `offline_delivery_evidence.rs`, `offline_expenditure_request.rs`, `offline_fiscal_report.rs`, `offline_restrictions.rs`, `offline_revenue_evidence.rs`, `pending_operations.rs`. The pinned owner design declares `src/offline/mod.rs` at line 3437.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic owner qualification is required for effects and idempotency. An offline approval or sync acknowledgement is provisional until the current fenced writer, period and authority are confirmed. A lost reply must resolve by original operation; no automatic money movement. Expose these declared child interfaces: `authority_expiry.rs`, `cached_appropriation_authority.rs`, `cached_fiscal_context.rs`, `capabilities.rs`, `delegated_authority.rs`, `delegated_spending_envelope.rs`, `local_authority.rs`, `offline_delivery_evidence.rs`, `offline_expenditure_request.rs`, `offline_fiscal_report.rs`, `offline_restrictions.rs`, `offline_revenue_evidence.rs`, `pending_operations.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `authority_expiry.rs`, `cached_appropriation_authority.rs`, `cached_fiscal_context.rs`, `capabilities.rs`, `delegated_authority.rs`, `delegated_spending_envelope.rs`, `local_authority.rs`, `offline_delivery_evidence.rs`, `offline_expenditure_request.rs`, `offline_fiscal_report.rs`, `offline_restrictions.rs`, `offline_revenue_evidence.rs`, `pending_operations.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified owner effect evidence
   ↓
Src Offline interface composition
   ↓
durable fiscal coordination and replay
~~~

# Scalability

No semantic limit is imposed on eligible offline module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `RevisionConflict`, `RestoreBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `AuthorityEdition`, `FiscalPeriod`, `CommitReceipt`, `OriginSequence`, `Outcome`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two concurrent reservations for USD 60 each against USD 100 cannot both succeed. Lose the successful reply and resolve the original ID without adding a second reservation; an expired offline authority is rejected. For this module, compare closure over `authority_expiry.rs`, `cached_appropriation_authority.rs`, `cached_fiscal_context.rs`, `capabilities.rs`, `delegated_authority.rs`, `delegated_spending_envelope.rs`, `local_authority.rs`, `offline_delivery_evidence.rs`, `offline_expenditure_request.rs`, `offline_fiscal_report.rs`, `offline_restrictions.rs`, `offline_revenue_evidence.rs`, `pending_operations.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
