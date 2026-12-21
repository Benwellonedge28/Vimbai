<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `failure_isolation.rs`, `incomplete_financial_evidence.rs`, `interrupted_operation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `unavailable_budget_control.rs`, `unavailable_treasury_reference.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 3589.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Atomic owner qualification is required for effects and idempotency. An offline approval or sync acknowledgement is provisional until the current fenced writer, period and authority are confirmed. A lost reply must resolve by original operation; no automatic money movement. Expose these declared child interfaces: `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `failure_isolation.rs`, `incomplete_financial_evidence.rs`, `interrupted_operation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `unavailable_authority.rs`, `unavailable_budget_control.rs`, `unavailable_treasury_reference.rs`. Importing them does not grant fiscal authority or perform an effect. Keep the previously verified interfaces `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `failure_isolation.rs`, `incomplete_financial_evidence.rs`, `interrupted_operation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `unavailable_budget_control.rs`, `unavailable_treasury_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped operation and qualified owner effect evidence
   ↓
Src Resilience composition boundary
   ↓
durable fiscal coordination and replay
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `RevisionConflict`, `RestoreBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `AuthorityEdition`, `FiscalPeriod`, `CommitReceipt`, `OriginSequence`, `Outcome`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two concurrent reservations for USD 60 each against USD 100 cannot both succeed. Lose the successful reply and resolve the original ID without adding a second reservation; an expired offline authority is rejected. Exercise the composition with the verified neighboring interfaces `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `failure_isolation.rs`, `incomplete_financial_evidence.rs`, `interrupted_operation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `unavailable_budget_control.rs`, `unavailable_treasury_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
