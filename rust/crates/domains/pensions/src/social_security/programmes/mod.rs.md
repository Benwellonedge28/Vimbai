# Ownership

This file owns the social security / programmes module surface contract for Pensions `social_security/programmes`. The planned target `src/social_security/programmes/mod.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 1517.

Exact planned placement: [pinned master](../../../PENSIONS-DESIGN.md) at source line 1517; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. Expose only mapped local interfaces: `contributory_pension.rs`, `disability.rs`, `means_tested_pension.rs`, `non_contributory_pension.rs`, `old_age.rs`, `public_service_pension.rs`, `survivor.rs`, `universal_pension.rs`. Importing the module does not advance a business state.

Reconciliation rule: Programme-type metadata retains stable programme and source coverage references; overlapping observations do not establish eligibility, award or combined credited duration. Exact direct child contracts: `contributory_pension.rs`, `disability.rs`, `means_tested_pension.rs`, `non_contributory_pension.rs`, `old_age.rs`, `public_service_pension.rs`, `survivor.rs`, `universal_pension.rs`. Direct child contracts: `contributory_pension.rs`, `disability.rs`, `means_tested_pension.rs`, `non_contributory_pension.rs`, `old_age.rs`, `public_service_pension.rs`, `survivor.rs`, `universal_pension.rs`.

# Integration

```text
approved scheme edition and authorized residency or service records
   ↓
social security / programmes module surface
   ↓
benefit or compliance specialist review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible social security / programmes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic programme descriptors each reference the same six-month observed interval but have distinct source references; return both evidence records with overlap indicated, not twelve months of qualified credit and no award or payment.

Apply [P05](../../../PENSIONS-ACCEPTANCE-164.md#p05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
