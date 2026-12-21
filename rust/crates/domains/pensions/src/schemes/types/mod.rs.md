# Ownership

This file owns the schemes / types module surface contract for Pensions `schemes/types`. The planned target `src/schemes/types/mod.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 399.

Exact planned placement: [pinned master](../../../PENSIONS-DESIGN.md) at source line 399; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. Expose only mapped local interfaces: `cash_balance.rs`, `collective.rs`, `community.rs`, `cooperative.rs`, `custom.rs`, `defined_benefit.rs`, `defined_contribution.rs`, `hybrid.rs`, `micro_pension.rs`, `occupational.rs`, `personal.rs`, `public_sector.rs`, `social_security.rs`. Importing the module does not advance a business state.

Reconciliation rule: Scheme type registry composes only declared dated descriptors; a type label is not a membership, credited-service result or benefit award. Exact direct child contracts: `cash_balance.rs`, `collective.rs`, `community.rs`, `cooperative.rs`, `custom.rs`, `defined_benefit.rs`, `defined_contribution.rs`, `hybrid.rs`, `micro_pension.rs`, `occupational.rs`, `personal.rs`, `public_sector.rs`, `social_security.rs`. Direct child contracts: `cash_balance.rs`, `collective.rs`, `community.rs`, `cooperative.rs`, `custom.rs`, `defined_benefit.rs`, `defined_contribution.rs`, `hybrid.rs`, `micro_pension.rs`, `occupational.rs`, `personal.rs`, `public_sector.rs`, `social_security.rs`.

# Integration

```text
scheme authority and validated employment history
   ↓
schemes / types module surface
   ↓
member and entitlement records
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible schemes / types module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ServiceConflict`, `BeneficiaryUnverified`, `RuleEditionUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply two synthetic schema descriptors both labelled Scheme X with distinct type and edition IDs and overlapping observation intervals; retain both records, report overlap independently of type selection, and create no membership or award.

Apply [P01](../../../PENSIONS-ACCEPTANCE-164.md#p01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
