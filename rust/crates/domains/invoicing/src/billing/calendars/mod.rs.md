<!-- Src Billing Calendars composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src billing calendars module surface and declared child composition, including `anniversary.rs`, `billing_anchor.rs`, `billing_calendar.rs`, `business_day_binding.rs`, `calendar_period.rs`, `timezone_binding.rs`. The pinned owner design declares `src/billing/calendars/mod.rs` at line 962.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Expose declared child interfaces: `anniversary.rs`, `billing_anchor.rs`, `billing_calendar.rs`, `business_day_binding.rs`, `calendar_period.rs`, `timezone_binding.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `anniversary.rs`, `billing_anchor.rs`, `billing_calendar.rs`, `business_day_binding.rs`, `calendar_period.rs`, `timezone_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified usage, plan, calendar and latest accepted contract
   ↓
Src Billing Calendars composition boundary
   ↓
billing proposals and reviewed invoice candidate
~~~

# Scalability

No semantic limit is imposed on eligible billing / calendars module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten units observed but seven accepted at USD 2; candidate uses seven at USD 14. A duplicate billing tick does not issue a second invoice or charge anyone. Exercise the composition with the verified neighboring interfaces `anniversary.rs`, `billing_anchor.rs`, `billing_calendar.rs`, `business_day_binding.rs`, `calendar_period.rs`, `timezone_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
