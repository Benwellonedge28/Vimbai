# Ownership

This file owns the fraud risk reference contract for Insurance `claims/investigation`. The planned target `src/claims/investigation/fraud_risk_reference.rs` appears in the [pinned master](../../../INSURANCE-DESIGN.md) at source line 489.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Record assessment, adjudication, appeal, approved obligation and observed settlement as distinct, append-only facts. For fraud risk reference, pin the claims / investigation record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

An opaque externally supplied risk reference is not a determination of misconduct, claim rejection or authorization.

# Integration

```text
scoped incident report and policy evidence
   ↓
fraud risk reference
   ↓
claims decision review and independently owned settlement intake
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible fraud risk reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionSuperseded`, `SettlementUnverified`, `AmbiguousRecovery`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `incident_id`, `decision_revision`, `prior_decision_ref`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A claim C links unqualified risk reference R; it displays referral evidence only and adjudication remains unchanged.

Apply [I03](../../../INSURANCE-ACCEPTANCE-164.md#i03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
