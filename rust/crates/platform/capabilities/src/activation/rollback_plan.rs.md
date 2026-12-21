<!-- Capabilities rollback plan; planned design only, no implementation claimed. -->

# Ownership

This file owns the rollback plan contract for Capabilities `activation`. The planned target `src/activation/rollback_plan.rs` appears in the pinned master at source line 1336.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. For rollback plan, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records.

# Integration

~~~text
approved provider inventory and available version evidence
   ↓
Capabilities rollback plan
   ↓
admission and deployment review
~~~

# Scalability

No semantic limit is imposed on eligible rollback plan work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A depends on B and B on A; activation stops without executing either or altering current catalogue. An unavailable optional dependency yields explicit degraded mode only if documented. Separately verify this rollback plan read model reports unavailable rather than making an unqualified owner result appear complete.
