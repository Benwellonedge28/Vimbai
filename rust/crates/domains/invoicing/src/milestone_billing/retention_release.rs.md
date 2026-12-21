# Ownership

This file owns the retention release contract for Invoicing `milestone_billing`. The planned target `src/milestone_billing/retention_release.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1135.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Require exact contractual condition, original retained amount and authority evidence before reclassification. It is neither an external payment nor proof of discharge.

Keep held retention and approved release reference separate from actual applied settlement or invoice posting.

# Integration

```text
qualified usage, plan, calendar and latest accepted contract
   ↓
retention release
   ↓
billing proposals and reviewed invoice candidate
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible retention release work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): From USD100 approved gross with USD10 retention, proposed USD10 release only after exact closeout qualification. A delivery note alone retains the hold and creates no payment.

Shared acceptance context: Apply [M](../../INVOICING-ACCEPTANCE-159.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
