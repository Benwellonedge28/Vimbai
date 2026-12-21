# Ownership

This file owns the social security / population module surface contract for Pensions `social_security/population`. The planned target `src/social_security/population/mod.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 1537.

Exact planned placement: [pinned master](../../../PENSIONS-DESIGN.md) at source line 1537; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. Expose only mapped local interfaces: `beneficiary_population.rs`, `contributor_population.rs`, `demographic_projection_reference.rs`, `dependency_ratio.rs`, `population_reference.rs`. Importing the module does not advance a business state.

Reconciliation rule: Population descriptor edition and aggregate observation interval remain distinct from a projection reference; duplicate programme coverage is not a second confirmed population observation. Exact direct child contracts: `beneficiary_population.rs`, `contributor_population.rs`, `demographic_projection_reference.rs`, `dependency_ratio.rs`, `population_reference.rs`. Direct child contracts: `beneficiary_population.rs`, `contributor_population.rs`, `demographic_projection_reference.rs`, `dependency_ratio.rs`, `population_reference.rs`.

# Integration

```text
approved scheme edition and authorized residency or service records
   ↓
social security / population module surface
   ↓
benefit or compliance specialist review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible social security / population module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic aggregate programme records reference the same interval and an abstract cohort ID; both retain source IDs, overlap remains explicit, and a separately labelled hypothetical projection does not become an observed headcount.

Apply [P05](../../../PENSIONS-ACCEPTANCE-164.md#p05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
