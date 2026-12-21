# Ownership

This file owns the health module surface contract for Insurance `health`. The planned target `src/health/mod.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 595.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Product-specific evidence determines eligibility under an approved edition; observation and payment remain separate. Expose only mapped local interfaces: `coordination_of_benefits.rs`, `critical_illness.rs`, `direct_billing.rs`, `health_benefit_limits.rs`, `health_policy.rs`, `medical_claim.rs`, `medical_coverage.rs`, `preauthorization.rs`, `procedure_reference.rs`, `provider_network.rs`, `provider_reference.rs`, `reimbursement.rs`, `treatment_eligibility.rs`. Importing the module does not advance a business state.

The facade exposes supplied health-policy references, provider records, billing observations and claim statuses without diagnosis, medical interpretation or treatment decision.

# Integration

```text
bound product edition and authorized event evidence
   ↓
health module surface
   ↓
product-specific adjudication
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible health module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EventOutOfScope`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `covered_event_ref`, `occurrence_window`, `trigger_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture has policy P1, billed USD25 and no externally qualified receipt; reading the facade reports the billing observation and absent receipt, with no medical recommendation.

Apply [I04](../../INSURANCE-ACCEPTANCE-164.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
