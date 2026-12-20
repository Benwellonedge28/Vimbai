<!-- Src Foundation Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation contracts module surface and declared child composition, including `activation.rs`, `descriptor.rs`, `evidence.rs`, `lifecycle.rs`, `persistence.rs`, `profile.rs`, `provider.rs`, `registry.rs`, `resolution.rs`. The pinned owner design declares `src/foundation/contracts/mod.rs` at line 496.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. Expose the mapped local interfaces: `activation.rs`, `descriptor.rs`, `evidence.rs`, `lifecycle.rs`, `persistence.rs`, `profile.rs`, `provider.rs`, `registry.rs`, `resolution.rs`. Importing has no payment, authority, activation or execution side effects. Keep the previously verified interfaces `activation.rs`, `descriptor.rs`, `evidence.rs`, `lifecycle.rs`, `persistence.rs`, `profile.rs`, `provider.rs`, `registry.rs`, `resolution.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
registered owner contracts and stable identifiers
   ↓
Src Foundation Contracts composition boundary
   ↓
capability descriptor and discovery readers
~~~

# Scalability

No semantic limit is imposed on eligible foundation / contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A descriptor exists but no approved provider is registered; it resolves as unavailable or unknown, never executable. Exercise the composition with the verified neighboring interfaces `activation.rs`, `descriptor.rs`, `evidence.rs`, `lifecycle.rs`, `persistence.rs`, `profile.rs`, `provider.rs`, `registry.rs`, `resolution.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
