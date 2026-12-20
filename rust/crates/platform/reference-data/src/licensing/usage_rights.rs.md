<!-- Licensing / usage rights; planned design only, no implementation claimed. -->

# Ownership

This file owns the usage rights contract for Reference Data `licensing`. The planned target `src/licensing/usage_rights.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1000.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected effect is executed here.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For usage rights, link the licensing record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. A staged or aliased record is not an active owner edition; preserve scope, provenance and effective interval.

# Integration

~~~text
approved dataset change and current versioned governance decisions
   ↓
Licensing / usage rights
   ↓
publication and qualified reader admission
~~~

# Scalability

No semantic limit is imposed on eligible usage rights work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/licensing/usage_rights.rs, use an isolated fixture for this contract: For usage rights, link the licensing record to its original source edition, scope and cutoff. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
