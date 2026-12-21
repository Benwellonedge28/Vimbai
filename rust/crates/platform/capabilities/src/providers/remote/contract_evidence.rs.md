<!-- Capabilities contract evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the contract evidence contract for Capabilities `providers/remote`. The planned target `src/providers/remote/contract_evidence.rs` appears in the pinned master at source line 840.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. For contract evidence, pin the providers / remote record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

# Integration

~~~text
registered owner contracts and stable identifiers
   ↓
Capabilities contract evidence
   ↓
capability descriptor and discovery readers
~~~

# Scalability

No semantic limit is imposed on eligible contract evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A descriptor exists but no approved provider is registered; it resolves as unavailable or unknown, never executable. Separately verify this contract evidence read model reports unavailable rather than making an unqualified owner result appear complete.
