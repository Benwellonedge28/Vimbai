<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `legacy_book_association.rs`, `legacy_organisation.rs`, `migration_checkpoint.rs`, `migration_validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 1419.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. Expose only these mapped local interfaces: `legacy_access_fallback.rs`, `legacy_book_association.rs`, `legacy_detachment.rs`, `legacy_membership.rs`, `legacy_membership_key.rs`, `legacy_organisation.rs`, `legacy_roles.rs`, `migration_checkpoint.rs`, `migration_reconciliation.rs`, `migration_validation.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `legacy_book_association.rs`, `legacy_organisation.rs`, `migration_checkpoint.rs`, `migration_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Src Migration module boundary
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a lost revision reply, original ID lookup returns the applied lifecycle revision once. A snapshot with swapped memberships is blocked even if row totals agree. In a synthetic composition fixture, import each previously qualified child (`legacy_book_association.rs`, `legacy_organisation.rs`, `migration_checkpoint.rs`, `migration_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
