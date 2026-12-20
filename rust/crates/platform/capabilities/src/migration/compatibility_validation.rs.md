<!-- Migration / compatibility validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility validation contract for Capabilities `migration`. The planned target `src/migration/compatibility_validation.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1925.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. For compatibility validation, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
verified Book profile and versioned capability set
   ↓
Migration / compatibility validation
   ↓
Flutter presentation and qualified resolution
~~~

# Scalability

No semantic limit is imposed on eligible compatibility validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/migration/compatibility_validation.rs, use an isolated fixture for this contract: For compatibility validation, carry original identity, edition and accepted checkpoint. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
