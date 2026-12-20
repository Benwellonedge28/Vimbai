<!-- Cross Border Tax Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the cross border tax reference contract for Pensions `taxation_integration`. The pinned owner design declares `src/taxation_integration/cross_border_tax_reference.rs` at line 1937.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. For cross border tax reference, pin the taxation integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
approved scheme edition and authorized residency or service records
   ↓
Cross Border Tax Reference evidence boundary
   ↓
benefit or compliance specialist review
~~~

# Scalability

No semantic limit is imposed on eligible cross border tax reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Two programmes both report a six-month interval; preserve each sourced interval and do not credit twelve months without authorized coordination. At the cross border tax reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Linked reference or upstream status does not advance a downstream state without its owner evidence. Compare source result, not an inferred write.
