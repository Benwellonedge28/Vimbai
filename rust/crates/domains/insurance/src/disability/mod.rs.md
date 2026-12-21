# Ownership

This file owns the disability module surface contract for Insurance `disability`. The planned target `src/disability/mod.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 611.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Product-specific evidence determines eligibility under an approved edition; observation and payment remain separate. Expose only mapped local interfaces: `benefit_duration.rs`, `benefit_waiting_period.rs`, `continuing_eligibility.rs`, `disability_definition.rs`, `disability_policy.rs`, `eligibility_evidence.rs`, `income_protection.rs`. Importing the module does not advance a business state.

The facade exposes opaque supplied policy and benefit-status records without evaluating personal health, treatment or eligibility.

# Integration

```text
bound product edition and authorized event evidence
   ↓
disability module surface
   ↓
product-specific adjudication
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible disability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EventOutOfScope`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `covered_event_ref`, `occurrence_window`, `trigger_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture contains policy P1 and an externally recorded status S1 but no owner adjudication or receipt; the result displays these observations separately.

Apply [I04](../../INSURANCE-ACCEPTANCE-164.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
