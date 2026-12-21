<!-- Packs / activation plan; planned design only, no implementation claimed. -->

# Ownership

This file owns the activation plan contract for Capabilities `packs/activation`. The planned target `src/packs/activation/activation_plan.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 1431.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated by this companion.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. For activation plan, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records. This boundary returns internal catalogue or qualification evidence only; descriptor presence, dependency availability, entitlement, authorization and owner execution are distinct. For profile-sensitive branches, exercise Personal, Household, Community, Hustle, Sole Trader and Company separately; no default relabels ambiguous legacy profiles.

# Integration

~~~text
verified Book profile and versioned capability set
   ↓
Packs / activation plan
   ↓
Flutter presentation and qualified resolution
~~~

# Scalability

No semantic limit is imposed on eligible activation plan work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For activation plan, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. The latter must retain prior qualified state and cannot grant authority. For profile-sensitive branches, exercise Personal, Household, Community, Hustle, Sole Trader and Company separately; no default relabels ambiguous legacy profiles.
