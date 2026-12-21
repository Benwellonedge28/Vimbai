# Ownership

This file owns the billing milestone contract for Invoicing `milestone_billing`. The planned target `src/milestone_billing/billing_milestone.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1129.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Carry billing milestone with the exact named milestone billing record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Keep contractual milestone identity, completion and independent acceptance as different inputs before draft eligibility.

# Integration

```text
qualified usage, plan, calendar and latest accepted contract
   ↓
billing milestone
   ↓
billing proposals and reviewed invoice candidate
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible billing milestone work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three milestones share dates. Delivery completion for M1 without accepted evidence leaves it ineligible, while accepted M2 affects only M2 and cannot charge M1.

Shared acceptance context: Apply [M](../../INVOICING-ACCEPTANCE-159.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
