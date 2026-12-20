<!-- Packs / rollback plan; planned design only, no implementation claimed. -->

# Ownership

This file owns the rollback plan contract for Capabilities `packs/updates`. The planned target `src/packs/updates/rollback_plan.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 1436.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. For rollback plan, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
verified Book profile and versioned capability set
   ↓
Packs / rollback plan
   ↓
Flutter presentation and qualified resolution
~~~

# Scalability

No semantic limit is imposed on eligible rollback plan work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/packs/updates/rollback_plan.rs, use an isolated fixture for this contract: For rollback plan, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
