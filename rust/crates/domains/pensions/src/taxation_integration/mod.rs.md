<!-- Src Taxation Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `reconciliation.rs`, `tax_reporting_inputs.rs`. The pinned owner design declares `src/taxation_integration/mod.rs` at line 1929.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. Expose only mapped local interfaces: `benefit_tax_context.rs`, `contribution_relief_reference.rs`, `contribution_tax_context.rs`, `cross_border_tax_reference.rs`, `employer_tax_reference.rs`, `lump_sum_tax_reference.rs`, `reconciliation.rs`, `tax_reporting_inputs.rs`, `transfer_tax_reference.rs`, `withholding_reference.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `reconciliation.rs`, `tax_reporting_inputs.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved scheme edition and authorized residency or service records
   ↓
Src Taxation Integration interface composition
   ↓
benefit or compliance specialist review
~~~

# Scalability

No semantic limit is imposed on eligible taxation integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two programmes both report a six-month interval; preserve each sourced interval and do not credit twelve months without authorized coordination. For this module, compare closure over `reconciliation.rs`, `tax_reporting_inputs.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
