<!-- Configuration / conflicts; planned design only, no implementation claimed. -->

# Ownership

This file owns the conflicts contract for Capabilities `configuration/validation`. The planned target `src/configuration/validation/conflicts.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 1288.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected or external action runs here.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. For conflicts, pin the configuration / validation record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Catalogue presence, readiness, entitlement, authorization and completed owner effects are independently evidenced.

# Integration

~~~text
verified Book profile and versioned capability set
   ↓
Configuration / conflicts
   ↓
Flutter presentation and qualified resolution
~~~

# Scalability

No semantic limit is imposed on eligible conflicts work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for conflicts, pin the configuration / validation record, effective window and scope. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
