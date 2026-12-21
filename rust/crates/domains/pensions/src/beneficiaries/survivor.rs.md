# Ownership

This file owns the survivor contract for Pensions `beneficiaries`. The planned target `src/beneficiaries/survivor.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 552.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. For survivor, pin the beneficiaries record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

A survivor reference connects to the original scheme member and independent beneficiary record, without inferring eligibility from a label.

# Integration

```text
scheme authority and validated employment history
   ↓
survivor
   ↓
member and entitlement records
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible survivor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ServiceConflict`, `BeneficiaryUnverified`, `RuleEditionUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two beneficiaries named Sam are attached to different original member references; the review retains both separately and approves neither automatically.

Apply [P01](../../PENSIONS-ACCEPTANCE-164.md#p01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
