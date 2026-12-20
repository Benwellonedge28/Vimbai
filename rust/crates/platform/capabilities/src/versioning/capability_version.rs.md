<!-- Versioning / capability version; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability version contract for Capabilities `versioning`. The planned target `src/versioning/capability_version.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1900.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated by this companion.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. For capability version, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness. This boundary returns internal catalogue or qualification evidence only; descriptor presence, dependency availability, entitlement, authorization and owner execution are distinct.

# Integration

~~~text
approved provider inventory and available version evidence
   ↓
Versioning / capability version
   ↓
admission and deployment review
~~~

# Scalability

No semantic limit is imposed on eligible capability version work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For capability version, pin provider, applicable version and dependency evidence. The latter must retain prior qualified state and cannot grant authority.
