<!-- Reporting Requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the reporting requirements contract for Pensions `compliance`. The planned target `src/compliance/reporting_requirements.rs` is declared in its pinned owner design, line 1907.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. For reporting requirements, require current scoped access and report the evidence edition and cutoff; redact protected contents before export and keep not-run distinct from empty.

# Integration

~~~text
approved scheme edition and authorized residency or service records
   ↓
Reporting Requirements
   ↓
benefit or compliance specialist review
~~~

# Scalability

No semantic limit is imposed on eligible reporting requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two programmes both report a six-month interval; preserve each sourced interval and do not credit twelve months without authorized coordination. In the reporting requirements projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
