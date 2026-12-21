<!-- Src Subscriptions Plans module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named plans module interfaces, including `plan.rs`, `plan_availability.rs`, `plan_billing_terms.rs`, `plan_component.rs`, `plan_price.rs`, `plan_registry.rs`, `plan_version.rs`. The pinned owner design declares `src/subscriptions/plans/mod.rs` at line 1010.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Expose declared child interfaces: `plan.rs`, `plan_availability.rs`, `plan_billing_terms.rs`, `plan_component.rs`, `plan_price.rs`, `plan_registry.rs`, `plan_version.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `plan.rs`, `plan_availability.rs`, `plan_billing_terms.rs`, `plan_component.rs`, `plan_price.rs`, `plan_registry.rs`, `plan_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified usage, plan, calendar and latest accepted contract
   ↓
Src Subscriptions Plans module boundary
   ↓
billing proposals and reviewed invoice candidate
~~~

# Scalability

No semantic limit is imposed on eligible subscriptions / plans module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten units observed but seven accepted at USD 2; candidate uses seven at USD 14. A duplicate billing tick does not issue a second invoice or charge anyone. In a synthetic composition fixture, import each previously qualified child (`plan.rs`, `plan_availability.rs`, `plan_billing_terms.rs`, `plan_component.rs`, `plan_price.rs`, `plan_registry.rs`, `plan_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
