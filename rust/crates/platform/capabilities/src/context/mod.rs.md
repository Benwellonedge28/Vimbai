<!-- Src Context interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `book_reference.rs`, `caller_reference.rs`, `capability_context.rs`, `configuration_revision.rs`, `deployment_reference.rs`, `device_reference.rs`, `execution_mode.rs`, `jurisdiction_reference.rs`, `node_reference.rs`, `organisation_reference.rs`, `requested_operation.rs`, `validation.rs`. The pinned owner design declares `src/context/mod.rs` at line 992.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. Expose the mapped local interfaces: `book_reference.rs`, `caller_reference.rs`, `capability_context.rs`, `configuration_revision.rs`, `deployment_reference.rs`, `device_reference.rs`, `execution_mode.rs`, `jurisdiction_reference.rs`, `node_reference.rs`, `organisation_reference.rs`, `requested_operation.rs`, `validation.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `book_reference.rs`, `caller_reference.rs`, `capability_context.rs`, `configuration_revision.rs`, `deployment_reference.rs`, `device_reference.rs`, `execution_mode.rs`, `jurisdiction_reference.rs`, `node_reference.rs`, `organisation_reference.rs`, `requested_operation.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified Book profile and versioned capability set
   ↓
Src Context interface composition
   ↓
Flutter presentation and qualified resolution
~~~

# Scalability

No semantic limit is imposed on eligible context module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Hustle and Sole Trader retain distinct IDs. A legacy Business with insufficient evidence remains mapped to unresolved legacy state, not a new default profile. For this module, compare closure over `book_reference.rs`, `caller_reference.rs`, `capability_context.rs`, `configuration_revision.rs`, `deployment_reference.rs`, `device_reference.rs`, `execution_mode.rs`, `jurisdiction_reference.rs`, `node_reference.rs`, `organisation_reference.rs`, `requested_operation.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
