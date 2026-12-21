# Ownership

This file owns the billing engine contract for Invoicing `billing`. The planned target `src/billing/billing_engine.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at source line 953.

Exact owning design pin: [rust/crates/domains/invoicing/INVOICING-DESIGN.md:953](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L953).

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Carry billing engine with the exact named billing record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

**File-specific invariant:** Future billing-calculation interface records declared plan, term and usage revision and candidate result independently of approved invoice or charge. Existing flat billing.rs remains the sole active root; no runtime implementation or migration. Inert records only, no operations.

# Integration

```text
qualified usage, plan, calendar and latest accepted contract
   ↓
billing engine
   ↓
billing proposals and reviewed invoice candidate
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible billing engine work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M](../../INVOICING-ACCEPTANCE-159.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Plan P1/v1 usage snapshot U1; v2 missing usage. Candidate result for v2 unresolved (not zero); retained v1 candidate and no charge or invoice.

Original acceptance trace: `rust/crates/domains/invoicing/INVOICING-ACCEPTANCE-159.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
