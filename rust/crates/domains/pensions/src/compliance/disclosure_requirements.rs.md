# Ownership

This file owns the disclosure requirements contract for Pensions `compliance`. The planned target `src/compliance/disclosure_requirements.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 1906.

Exact planned placement: [pinned master](../../PENSIONS-DESIGN.md) at source line 1906; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. For disclosure requirements, carry reason and decision edition, applying only to the effective scope; correction or appeal creates a linked record and cannot delete prior evidence.

Reconciliation rule: The disclosure requirement reference preserves original document identity and exact edition without assuming delivery or acceptance.

# Integration

```text
approved scheme edition and authorized residency or service records
   ↓
disclosure requirements
   ↓
benefit or compliance specialist review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible disclosure requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A toy plan has disclosure requirement D2 but no delivered document receipt; read D2 and delivery unresolved.

Apply [P05](../../PENSIONS-ACCEPTANCE-164.md#p05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
