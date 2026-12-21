<!-- Policies / privacy policy binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the privacy policy binding contract for Alerts `policies/governance`. The planned target `src/policies/governance/privacy_policy_binding.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 2252.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For privacy policy binding, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
approved rule and allowed evidence projection
   ↓
Policies / privacy policy binding
   ↓
review, policy owners and authorized metrics
~~~

# Scalability

No semantic limit is imposed on eligible privacy policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/policies/governance/privacy_policy_binding.rs, use an isolated fixture for this contract: For privacy policy binding, use registered scope and independently approved destination with current authority. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
