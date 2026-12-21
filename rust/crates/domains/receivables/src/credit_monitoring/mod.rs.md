# Ownership

This file owns the credit monitoring module surface contract for Receivables `credit_monitoring`. The planned target `src/credit_monitoring/mod.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 1325.


Exact planned placement: [pinned master](../../RECEIVABLES-DESIGN.md) at source line 1325; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

A charge, penalty, terms change or reference rate requires scoped reviewed authorization and version. Quote direction and exact basis are separate. An exposure score or history does not approve decisions, grant rights or execute payment. Expose declared child interfaces: `broken_payment_promise.rs`, `concentration_exposure.rs`, `credit_grade_change_binding.rs`, `credit_limit_breach.rs`, `debtor_exposure_snapshot.rs`, `deteriorating_credit_signal.rs`, `insolvency_evidence_binding.rs`, `missed_payment.rs`, `monitoring_context.rs`, `monitoring_evidence.rs`, `monitoring_policy.rs`, `overdue_trend.rs`, `payment_behaviour.rs`, `repeated_payment_delay.rs`, `risk_escalation_binding.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Monitoring view retains observation cutoff and sample coverage rather than interpreting missing observations as a favorable trend.

# Integration

```text
qualified contract terms and reviewed source observations
   ↓
credit monitoring module surface
   ↓
bounded exposure and terms review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible credit monitoring module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsUnqualified`, `QuoteMissing`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TermsId`, `Edition`, `DebtorRef`, `EffectivePeriod`, `Currency`, `RateBasis`, `ApprovalRef`, `QuoteRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Fixture debtor age observation June present and July missing; status shows June observed, July unknown and trend incomplete.

Apply [D](../../RECEIVABLES-ACCEPTANCE-158.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
