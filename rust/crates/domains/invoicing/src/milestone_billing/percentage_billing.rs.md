# Ownership

This file owns the percentage billing contract for Invoicing `milestone_billing`. The planned target `src/milestone_billing/percentage_billing.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1133.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Carry percentage billing with the exact named milestone billing record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Apply the approved percentage to qualified exact base, representing cumulatively accepted progress separately from prior billed amount.

# Integration

```text
qualified usage, plan, calendar and latest accepted contract
   ↓
percentage billing
   ↓
billing proposals and reviewed invoice candidate
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible percentage billing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Approved USD100 base at cumulative 60% less USD40 already billed proposes USD20 this cycle. Missing prior-billed evidence remains unresolved rather than billing USD60 again.

Shared acceptance context: Apply [M](../../INVOICING-ACCEPTANCE-159.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
