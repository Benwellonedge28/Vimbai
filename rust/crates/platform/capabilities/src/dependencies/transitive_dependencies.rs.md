<!-- Dependencies / transitive dependencies; planned design only, no implementation claimed. -->

# Ownership

This file owns the transitive dependencies contract for Capabilities `dependencies`. The planned target `src/dependencies/transitive_dependencies.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1189.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. For transitive dependencies, pin the dependencies record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states.

# Integration

~~~text
approved provider inventory and available version evidence
   ↓
Dependencies / transitive dependencies
   ↓
admission and deployment review
~~~

# Scalability

No semantic limit is imposed on eligible transitive dependencies work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For transitive dependencies, pin the dependencies record, effective window and scope. Replace one previously qualifying dependency with an unknown result in an otherwise identical replay; do not report readiness or allowance.
