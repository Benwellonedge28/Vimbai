# Ownership

This file owns the disability service contract for Pensions `service`. The planned target `src/service/disability_service.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 767.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:767](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L767).

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. For disability service, pin the service record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

**File-specific invariant:** Disability service record links original opaque service period and supplied eligibility-review reference separately from clinical data or adjudication.

# Integration

```text
scheme authority and validated employment history
   ↓
disability service
   ↓
member and entitlement records
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible disability service work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two mock service records have matching date labels but distinct original period IDs, only one has supplied review pointer. Catalogue preserves distinct evidence states with no decision or health details.

Original acceptance trace: `rust/crates/domains/pensions/PENSIONS-ACCEPTANCE-164.md#p01`. This is design qualification only; execution and owner acceptance remain NotRun.
