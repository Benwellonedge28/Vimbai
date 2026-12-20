<!-- Foundation / limits; planned design only, no implementation claimed. -->

# Ownership

This file owns the limits contract for Capabilities `foundation`. The planned target `src/foundation/limits.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 491.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. For limits, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
registered owner contracts and stable identifiers
   ↓
Foundation / limits
   ↓
capability descriptor and discovery readers
~~~

# Scalability

No semantic limit is imposed on eligible limits work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/foundation/limits.rs, use an isolated fixture for this contract: For limits, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
