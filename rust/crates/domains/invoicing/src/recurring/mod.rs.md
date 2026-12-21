<!-- Src Recurring interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `catch_up_billing.rs`, `duplicate_prevention.rs`, `missed_occurrence.rs`, `next_billing_date.rs`, `recurrence_rule.rs`, `recurring_contract.rs`, `recurring_generation.rs`, `recurring_schedule.rs`, `recurring_template.rs`, `scheduler_binding.rs`, `skipped_occurrence.rs`. The pinned owner design declares `src/recurring/mod.rs` at line 1067.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Expose declared child interfaces: `catch_up_billing.rs`, `duplicate_prevention.rs`, `missed_occurrence.rs`, `next_billing_date.rs`, `recurrence_rule.rs`, `recurring_contract.rs`, `recurring_generation.rs`, `recurring_schedule.rs`, `recurring_template.rs`, `scheduler_binding.rs`, `skipped_occurrence.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `catch_up_billing.rs`, `duplicate_prevention.rs`, `missed_occurrence.rs`, `next_billing_date.rs`, `recurrence_rule.rs`, `recurring_contract.rs`, `recurring_generation.rs`, `recurring_schedule.rs`, `recurring_template.rs`, `scheduler_binding.rs`, `skipped_occurrence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified usage, plan, calendar and latest accepted contract
   ↓
Src Recurring interface composition
   ↓
billing proposals and reviewed invoice candidate
~~~

# Scalability

No semantic limit is imposed on eligible recurring module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten units observed but seven accepted at USD 2; candidate uses seven at USD 14. A duplicate billing tick does not issue a second invoice or charge anyone. For this module, compare closure over `catch_up_billing.rs`, `duplicate_prevention.rs`, `missed_occurrence.rs`, `next_billing_date.rs`, `recurrence_rule.rs`, `recurring_contract.rs`, `recurring_generation.rs`, `recurring_schedule.rs`, `recurring_template.rs`, `scheduler_binding.rs`, `skipped_occurrence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
