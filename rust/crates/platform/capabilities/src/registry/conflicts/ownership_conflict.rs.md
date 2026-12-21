<!-- Registry / ownership conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns the ownership conflict contract for Capabilities `registry/conflicts`. The planned target `src/registry/conflicts/ownership_conflict.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 744.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. For ownership conflict, pin the registry / conflicts record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states.

# Integration

~~~text
registered owner contracts and stable identifiers
   ↓
Registry / ownership conflict
   ↓
capability descriptor and discovery readers
~~~

# Scalability

No semantic limit is imposed on eligible ownership conflict work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For ownership conflict, pin the registry / conflicts record, effective window and scope. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.
