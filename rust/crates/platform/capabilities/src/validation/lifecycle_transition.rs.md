<!-- Validation / lifecycle transition; planned design only, no implementation claimed. -->

# Ownership

This file owns the lifecycle transition contract for Capabilities `validation`. The planned target `src/validation/lifecycle_transition.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2190.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. For lifecycle transition, pin the validation record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states.

# Integration

~~~text
approved provider inventory and available version evidence
   ↓
Validation / lifecycle transition
   ↓
admission and deployment review
~~~

# Scalability

No semantic limit is imposed on eligible lifecycle transition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For lifecycle transition, pin the validation record, effective window and scope. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.
