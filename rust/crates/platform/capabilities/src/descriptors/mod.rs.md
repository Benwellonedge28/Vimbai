<!-- Src Descriptors interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `builder.rs`, `classification.rs`, `compatibility.rs`, `contracts.rs`, `data_requirements.rs`, `descriptor.rs`, `lifecycle.rs`, `operations.rs`, `ownership.rs`, `prerequisites.rs`, `presentation.rs`, `provenance.rs`, `side_effects.rs`, `supported_modes.rs`. The pinned owner design declares `src/descriptors/mod.rs` at line 599.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. Expose the mapped local interfaces: `builder.rs`, `classification.rs`, `compatibility.rs`, `contracts.rs`, `data_requirements.rs`, `descriptor.rs`, `lifecycle.rs`, `operations.rs`, `ownership.rs`, `prerequisites.rs`, `presentation.rs`, `provenance.rs`, `side_effects.rs`, `supported_modes.rs`, `validation/`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `builder.rs`, `classification.rs`, `compatibility.rs`, `contracts.rs`, `data_requirements.rs`, `descriptor.rs`, `lifecycle.rs`, `operations.rs`, `ownership.rs`, `prerequisites.rs`, `presentation.rs`, `provenance.rs`, `side_effects.rs`, `supported_modes.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
registered owner contracts and stable identifiers
   ↓
Src Descriptors interface composition
   ↓
capability descriptor and discovery readers
~~~

# Scalability

No semantic limit is imposed on eligible descriptors module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A descriptor exists but no approved provider is registered; it resolves as unavailable or unknown, never executable. For this module, compare closure over `builder.rs`, `classification.rs`, `compatibility.rs`, `contracts.rs`, `data_requirements.rs`, `descriptor.rs`, `lifecycle.rs`, `operations.rs`, `ownership.rs`, `prerequisites.rs`, `presentation.rs`, `provenance.rs`, `side_effects.rs`, `supported_modes.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
