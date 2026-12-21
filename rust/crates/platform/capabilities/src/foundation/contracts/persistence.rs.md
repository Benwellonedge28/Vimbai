<!-- Foundation / persistence; planned design only, no implementation claimed. -->

# Ownership

This file owns the persistence contract for Capabilities `foundation/contracts`. The planned target `src/foundation/contracts/persistence.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 505.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected or external action runs here.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. For persistence, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights. Catalogue presence, readiness, entitlement, authorization and completed owner effects are independently evidenced.

# Integration

~~~text
registered owner contracts and stable identifiers
   ↓
Foundation / persistence
   ↓
capability descriptor and discovery readers
~~~

# Scalability

No semantic limit is imposed on eligible persistence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for persistence, carry original identity, edition and accepted checkpoint. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
