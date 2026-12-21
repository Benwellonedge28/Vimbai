# Ownership

This file owns the contribution requirements contract for Pensions `compliance`. The planned target `src/compliance/contribution_requirements.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 1902.

Exact planned placement: [pinned master](../../PENSIONS-DESIGN.md) at source line 1902; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. For contribution requirements, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once.

Reconciliation rule: The contribution requirement descriptor retains supplied document edition and associated record scope independently from any confirmed contribution receipt.

# Integration

```text
approved scheme edition and authorized residency or service records
   ↓
contribution requirements
   ↓
benefit or compliance specialist review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible contribution requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy plan P1 references requirement C2 but receipt unavailable; display C2 and receipt unknown without calculating contributions.

Apply [P05](../../PENSIONS-ACCEPTANCE-164.md#p05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
