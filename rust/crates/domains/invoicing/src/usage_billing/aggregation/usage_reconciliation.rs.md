<!-- Usage billing / usage reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the usage reconciliation contract for Invoicing `usage_billing/aggregation`. The planned target `src/usage_billing/aggregation/usage_reconciliation.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at source line 1115.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants. No protected action is initiated by this companion.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Usage reconciliation binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates. A candidate invoice, qualified issuance, verified application and a durable posting receipt are separate evidence states. No settlement or external dispatch here.

# Integration

~~~text
qualified usage, plan, calendar and latest accepted contract
   ↓
Usage billing / usage reconciliation
   ↓
billing proposals and reviewed invoice candidate
~~~

# Scalability

No semantic limit is imposed on eligible usage reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Usage reconciliation binds exact amounts, sign, currency, original account and both source IDs. The latter must retain prior qualified state and cannot grant authority. Lose the first reply, replay under the original operation ID, then submit contrasting evidence under the same ID; re-read the original outcome and reject the conflict without a second mutation.
