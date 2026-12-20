<!-- Src Events interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allotment_events.rs`, `appropriation_events.rs`, `borrowing_authority_events.rs`, `definitions.rs`, `disclosure_events.rs`, `envelope_reference.rs`, `event_version.rs`, `expenditure_authority_events.rs`, `fiscal_authority_events.rs`, `fiscal_policy_events.rs`, `fiscal_reporting_events.rs`, `fiscal_risk_events.rs`, `fiscal_rule_events.rs`, `guarantee_events.rs`, `public_programme_events.rs`, `revenue_events.rs`, `transfer_events.rs`, `validation.rs`, `warrant_events.rs`. The pinned owner design declares `src/events/mod.rs` at line 3380.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic owner qualification is required for effects and idempotency. An offline approval or sync acknowledgement is provisional until the current fenced writer, period and authority are confirmed. A lost reply must resolve by original operation; no automatic money movement. Expose these declared child interfaces: `allotment_events.rs`, `appropriation_events.rs`, `borrowing_authority_events.rs`, `definitions.rs`, `disclosure_events.rs`, `envelope_reference.rs`, `event_version.rs`, `expenditure_authority_events.rs`, `fiscal_authority_events.rs`, `fiscal_policy_events.rs`, `fiscal_reporting_events.rs`, `fiscal_risk_events.rs`, `fiscal_rule_events.rs`, `guarantee_events.rs`, `public_programme_events.rs`, `revenue_events.rs`, `transfer_events.rs`, `validation.rs`, `warrant_events.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `allotment_events.rs`, `appropriation_events.rs`, `borrowing_authority_events.rs`, `definitions.rs`, `disclosure_events.rs`, `envelope_reference.rs`, `event_version.rs`, `expenditure_authority_events.rs`, `fiscal_authority_events.rs`, `fiscal_policy_events.rs`, `fiscal_reporting_events.rs`, `fiscal_risk_events.rs`, `fiscal_rule_events.rs`, `guarantee_events.rs`, `public_programme_events.rs`, `revenue_events.rs`, `transfer_events.rs`, `validation.rs`, `warrant_events.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified owner effect evidence
   ↓
Src Events interface composition
   ↓
durable fiscal coordination and replay
~~~

# Scalability

No semantic limit is imposed on eligible events module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `RevisionConflict`, `RestoreBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `AuthorityEdition`, `FiscalPeriod`, `CommitReceipt`, `OriginSequence`, `Outcome`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two concurrent reservations for USD 60 each against USD 100 cannot both succeed. Lose the successful reply and resolve the original ID without adding a second reservation; an expired offline authority is rejected. For this module, compare closure over `allotment_events.rs`, `appropriation_events.rs`, `borrowing_authority_events.rs`, `definitions.rs`, `disclosure_events.rs`, `envelope_reference.rs`, `event_version.rs`, `expenditure_authority_events.rs`, `fiscal_authority_events.rs`, `fiscal_policy_events.rs`, `fiscal_reporting_events.rs`, `fiscal_risk_events.rs`, `fiscal_rule_events.rs`, `guarantee_events.rs`, `public_programme_events.rs`, `revenue_events.rs`, `transfer_events.rs`, `validation.rs`, `warrant_events.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
