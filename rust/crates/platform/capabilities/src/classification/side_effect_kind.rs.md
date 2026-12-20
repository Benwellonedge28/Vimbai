<!-- Classification / side effect kind; planned design only, no implementation claimed. -->

# Ownership

This file owns the side effect kind contract for Capabilities `classification`. The planned target `src/classification/side_effect_kind.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 690.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected or external action runs here.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. For side effect kind, pin the classification record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Catalogue presence, readiness, entitlement, authorization and completed owner effects are independently evidenced.

# Integration

~~~text
registered owner contracts and stable identifiers
   ↓
Classification / side effect kind
   ↓
capability descriptor and discovery readers
~~~

# Scalability

No semantic limit is imposed on eligible side effect kind work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for side effect kind, pin the classification record, effective window and scope. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
