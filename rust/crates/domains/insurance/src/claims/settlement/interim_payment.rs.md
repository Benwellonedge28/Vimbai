# Ownership

This file owns the interim payment contract for Insurance `claims/settlement`. The planned target `src/claims/settlement/interim_payment.rs` appears in the [pinned master](../../../INSURANCE-DESIGN.md) at source line 529.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Record assessment, adjudication, appeal, approved obligation and observed settlement as distinct, append-only facts. For interim payment, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once.

An interim payment observation applies only once against its scoped approved obligation and receipt identity.

# Integration

```text
scoped incident report and policy evidence
   ↓
interim payment
   ↓
claims decision review and independently owned settlement intake
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible interim payment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionSuperseded`, `SettlementUnverified`, `AmbiguousRecovery`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `incident_id`, `decision_revision`, `prior_decision_ref`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic approved obligation USD100 has one independently observed USD20 receipt imported twice; outstanding remains USD80 and no payment is initiated.

Apply [I03](../../../INSURANCE-ACCEPTANCE-164.md#i03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
