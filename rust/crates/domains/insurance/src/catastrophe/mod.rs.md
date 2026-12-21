# Ownership

This file owns the catastrophe module surface contract for Insurance `catastrophe`. The planned target `src/catastrophe/mod.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 954.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. Expose only mapped local interfaces: `affected_policy_identification.rs`, `aggregate_loss_reference.rs`, `catastrophe_claim_group.rs`, `catastrophe_event_reference.rs`, `catastrophe_model_reference.rs`, `catastrophe_response_coordination.rs`, `geographic_exposure_input.rs`. Importing the module does not advance a business state.

The facade retains the scope of event, exposure and claim-group records; grouping never establishes aggregate loss or settlement.

# Integration

```text
frozen approved model inputs and verified owner references
   ↓
catastrophe module surface
   ↓
actuarial review and Accounting
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible catastrophe module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotIncomplete`, `MeasurementUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture group has two distinct supplied claim references and no confirmed loss result; the group count remains two and loss unavailable.

Apply [I06](../../INSURANCE-ACCEPTANCE-164.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
