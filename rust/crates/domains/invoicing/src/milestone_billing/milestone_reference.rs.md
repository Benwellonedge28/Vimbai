<!-- Milestone Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the milestone reference contract for Invoicing `milestone_billing`. The pinned owner design declares `src/milestone_billing/milestone_reference.rs` at line 1128.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Milestone reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

# Integration

~~~text
qualified usage, plan, calendar and latest accepted contract
   ↓
Milestone Reference evidence boundary
   ↓
billing proposals and reviewed invoice candidate
~~~

# Scalability

No semantic limit is imposed on eligible milestone reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Ten units observed but seven accepted at USD 2; candidate uses seven at USD 14. A duplicate billing tick does not issue a second invoice or charge anyone. At the milestone reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Milestone reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. Compare the independent source result, not an inferred write.
