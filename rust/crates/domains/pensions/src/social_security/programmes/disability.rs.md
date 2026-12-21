# Ownership

This file owns the disability contract for Pensions `social_security/programmes`. The planned target `src/social_security/programmes/disability.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 1520.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. For disability, pin the social security / programmes record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Represent each independently supplied programme record and coverage interval, not a self-generated eligibility decision.

# Integration

```text
approved scheme edition and authorized residency or service records
   ↓
disability
   ↓
benefit or compliance specialist review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible disability work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two programmes each designate six overlapping months; retain both records and keep aggregate credit unresolved pending coordination.

Apply [P05](../../../PENSIONS-ACCEPTANCE-164.md#p05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
