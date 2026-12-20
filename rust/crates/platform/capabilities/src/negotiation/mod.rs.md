<!-- Src Negotiation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `agreement.rs`, `constraints.rs`, `downgrade_protection.rs`, `offer.rs`, `optional_capabilities.rs`, `rejection.rs`, `request.rs`, `required_capabilities.rs`, `selection.rs`, `supported_versions.rs`, `validation.rs`. The pinned owner design declares `src/negotiation/mod.rs` at line 1242.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. Expose the mapped local interfaces: `agreement.rs`, `constraints.rs`, `downgrade_protection.rs`, `offer.rs`, `optional_capabilities.rs`, `rejection.rs`, `request.rs`, `required_capabilities.rs`, `selection.rs`, `supported_versions.rs`, `validation.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `agreement.rs`, `constraints.rs`, `downgrade_protection.rs`, `offer.rs`, `optional_capabilities.rs`, `rejection.rs`, `request.rs`, `required_capabilities.rs`, `selection.rs`, `supported_versions.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved provider inventory and available version evidence
   ↓
Src Negotiation interface composition
   ↓
admission and deployment review
~~~

# Scalability

No semantic limit is imposed on eligible negotiation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A depends on B and B on A; activation stops without executing either or altering current catalogue. An unavailable optional dependency yields explicit degraded mode only if documented. For this module, compare closure over `agreement.rs`, `constraints.rs`, `downgrade_protection.rs`, `offer.rs`, `optional_capabilities.rs`, `rejection.rs`, `request.rs`, `required_capabilities.rs`, `selection.rs`, `supported_versions.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
