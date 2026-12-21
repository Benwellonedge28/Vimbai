# Ownership

This file owns the disability requirement contract for Pensions `eligibility`. The planned target `src/eligibility/disability_requirement.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 583.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:583](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L583).

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. For disability requirement, pin the eligibility record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

**File-specific invariant:** Disability requirement record stores supplied plan edition and evidence-reference status separate from actual diagnosis or entitlement determination. Reader never exposes medical data.

# Integration

```text
scheme authority and validated employment history
   ↓
disability requirement
   ↓
member and entitlement records
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible disability requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ServiceConflict`, `BeneficiaryUnverified`, `RuleEditionUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P01](../../PENSIONS-ACCEPTANCE-164.md#p01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic plan requirement descriptors share category and differ edition IDs, one missing supplied review pointer; list independent metadata and no diagnosis or award.

Original acceptance trace: `rust/crates/domains/pensions/PENSIONS-ACCEPTANCE-164.md#p01`. This is design qualification only; execution and owner acceptance remain NotRun.
