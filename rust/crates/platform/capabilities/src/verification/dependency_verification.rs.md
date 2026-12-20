<!-- Verification / dependency verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the dependency verification contract for Capabilities `verification`. The planned target `src/verification/dependency_verification.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2202.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. For dependency verification, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
approved provider inventory and available version evidence
   ↓
Verification / dependency verification
   ↓
admission and deployment review
~~~

# Scalability

No semantic limit is imposed on eligible dependency verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/verification/dependency_verification.rs, use an isolated fixture for this contract: For dependency verification, pin provider, applicable version and dependency evidence. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
