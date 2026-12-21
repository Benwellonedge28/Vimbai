# Ownership

This file owns the fraud integration module surface contract for Insurance `fraud_integration`. The planned target `src/fraud_integration/mod.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 964.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. Expose only mapped local interfaces: `duplicate_claim_signal.rs`, `fraud_assessment_reference.rs`, `inconsistent_evidence_signal.rs`, `investigation_outcome_reference.rs`, `investigation_referral.rs`, `suspicious_claim_signal.rs`. Importing the module does not advance a business state.

The facade preserves external signal, referral and outcome identities and their respective evidence status; none authorizes a claim action.

# Integration

```text
frozen approved model inputs and verified owner references
   ↓
fraud integration module surface
   ↓
actuarial review and Accounting
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible fraud integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotIncomplete`, `MeasurementUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture claim C links an external flag and an acknowledged referral but no formal outcome; two records remain distinct and no claim outcome changes.

Apply [I06](../../INSURANCE-ACCEPTANCE-164.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
