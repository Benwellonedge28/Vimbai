<!-- Recovery Payment Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery payment reference contract for Insurance `recoveries`. The pinned owner design declares `src/recoveries/recovery_payment_reference.rs` at line 575.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Record assessment, adjudication, appeal, approved obligation and observed settlement as distinct, append-only facts. For recovery payment reference, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once.

# Integration

~~~text
scoped incident report and policy evidence
   ↓
Recovery Payment Reference evidence boundary
   ↓
claims decision review and independently owned settlement intake
~~~

# Scalability

No semantic limit is imposed on eligible recovery payment reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionSuperseded`, `SettlementUnverified`, `AmbiguousRecovery`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `incident_id`, `decision_revision`, `prior_decision_ref`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Approve USD80 after adjudicating USD100; USD0 is verified received until evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50. At the recovery payment reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For recovery payment reference, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once. Compare source result, not an inferred write.
