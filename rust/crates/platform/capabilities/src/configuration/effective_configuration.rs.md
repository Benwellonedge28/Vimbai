<!-- Configuration / effective configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns the effective configuration contract for Capabilities `configuration`. The planned target `src/configuration/effective_configuration.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1278.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. For effective configuration, pin the configuration record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states. For profile-sensitive branches test Personal, Household, Community, Hustle, Sole Trader and Company without silently relabeling ambiguous legacy profiles.

# Integration

~~~text
verified Book profile and versioned capability set
   ↓
Configuration / effective configuration
   ↓
Flutter presentation and qualified resolution
~~~

# Scalability

No semantic limit is imposed on eligible effective configuration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For effective configuration, pin the configuration record, effective window and scope. Advance the injected clock across the relevant half-open interval boundary, then present the previously valid version; verify the returned stale, unknown, or ineligible state without extending it. For profile-sensitive branches test Personal, Household, Community, Hustle, Sole Trader and Company without silently relabeling ambiguous legacy profiles.
