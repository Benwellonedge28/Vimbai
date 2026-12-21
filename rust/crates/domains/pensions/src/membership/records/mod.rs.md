<!-- Src Membership Records module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named records module interfaces, including `contact_reference.rs`, `contribution_history.rs`, `employment_reference.rs`, `entitlement_history.rs`, `membership_history.rs`, `profile_reference.rs`. The pinned owner design declares `src/membership/records/mod.rs` at line 525.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. Expose only mapped local interfaces: `contact_reference.rs`, `contribution_history.rs`, `employment_reference.rs`, `entitlement_history.rs`, `membership_history.rs`, `profile_reference.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `contact_reference.rs`, `contribution_history.rs`, `employment_reference.rs`, `entitlement_history.rs`, `membership_history.rs`, `profile_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
scheme authority and validated employment history
   ↓
Src Membership Records module boundary
   ↓
member and entitlement records
~~~

# Scalability

No semantic limit is imposed on eligible membership / records module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ServiceConflict`, `BeneficiaryUnverified`, `RuleEditionUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration. In a synthetic composition fixture, import each previously qualified child (`contact_reference.rs`, `contribution_history.rs`, `employment_reference.rs`, `entitlement_history.rs`, `membership_history.rs`, `profile_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
