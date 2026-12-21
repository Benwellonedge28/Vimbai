# Ownership

This file owns the social security module surface contract for Pensions `social_security`. The planned target `src/social_security/mod.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 1507.

Exact planned placement: [pinned master](../../PENSIONS-DESIGN.md) at source line 1507; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. Expose only mapped local interfaces: `administration/`, `beneficiary.rs`, `contribution_record.rs`, `contributor.rs`, `coverage.rs`, `financing/`, `population/`, `programme.rs`, `programme_rules.rs`, `programmes/`, `social_insurance_reference.rs`. Importing the module does not advance a business state.

Reconciliation rule: Programme type, aggregate coverage, financing and administrative observations compose as independent scoped reference records; overlapping evidence does not silently become additive confirmed service. Exact direct child contracts: `administration/mod.rs`, `beneficiary.rs`, `contribution_record.rs`, `contributor.rs`, `coverage.rs`, `financing/mod.rs`, `population/mod.rs`, `programme.rs`, `programme_rules.rs`, `programmes/mod.rs`, `social_insurance_reference.rs`. Direct child contracts: `administration/mod.rs`, `beneficiary.rs`, `contribution_record.rs`, `contributor.rs`, `coverage.rs`, `financing/mod.rs`, `population/mod.rs`, `programme.rs`, `programme_rules.rs`, `programmes/mod.rs`, `social_insurance_reference.rs`.

# Integration

```text
approved scheme edition and authorized residency or service records
   ↓
social security module surface
   ↓
benefit or compliance specialist review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible social security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic programme A and B independently report same six-month coverage interval, each with separate financing and administrative observation IDs. Both records remain distinct and aggregate coverage is unresolved for overlap; no award, payment, or posting occurs.

Apply [P05](../../PENSIONS-ACCEPTANCE-164.md#p05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
