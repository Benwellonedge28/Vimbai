<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `allocation_validation.rs`, `capacity_validation.rs`, `cost_driver_validation.rs`, `cost_element_validation.rs`, `cost_object_validation.rs`, `cost_snapshot_validation.rs`, `cost_source_validation.rs`, `currency_validation.rs`, `methodology_validation.rs`, `quantity_validation.rs`, `rate_validation.rs`, `reconciliation_validation.rs`, `scope_validation.rs`, `validation_report.rs`, `variance_validation.rs`. The pinned owner design declares `src/validation/mod.rs` at line 2920.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Cutover compares identities, ownership, exact currency/amount, related records and source histories; equal counts and totals cannot override an ambiguous relationship. Keep legacy readers while unresolved records remain. Declare only these mapped child interfaces: `allocation_validation.rs`, `capacity_validation.rs`, `cost_driver_validation.rs`, `cost_element_validation.rs`, `cost_object_validation.rs`, `cost_snapshot_validation.rs`, `cost_source_validation.rs`, `currency_validation.rs`, `methodology_validation.rs`, `quantity_validation.rs`, `rate_validation.rs`, `reconciliation_validation.rs`, `scope_validation.rs`, `validation_report.rs`, `variance_validation.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `allocation_validation.rs`, `capacity_validation.rs`, `cost_driver_validation.rs`, `cost_element_validation.rs`, `cost_object_validation.rs`, `cost_snapshot_validation.rs`, `cost_source_validation.rs`, `currency_validation.rs`, `methodology_validation.rs`, `quantity_validation.rs`, `rate_validation.rs`, `reconciliation_validation.rs`, `scope_validation.rs`, `validation_report.rs`, `variance_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
legacy records and scoped source evidence
   ↓
Src Validation module boundary
   ↓
candidate qualification and cutover owners
~~~

# Scalability

No semantic limit is imposed on legitimate validation module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MigrationBlocked`, `LegacyBasisUnknown`, `RelationshipMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `LegacyId`, `LegacyRevision`, `Scope`, `MappingId`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationState`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two migrated jobs show equal aggregate values but swapped source references. Cutover blocks; old readers remain usable and no effects are recreated. In a synthetic composition fixture, import each previously qualified child (`allocation_validation.rs`, `capacity_validation.rs`, `cost_driver_validation.rs`, `cost_element_validation.rs`, `cost_object_validation.rs`, `cost_snapshot_validation.rs`, `cost_source_validation.rs`, `currency_validation.rs`, `methodology_validation.rs`, `quantity_validation.rs`, `rate_validation.rs`, `reconciliation_validation.rs`, `scope_validation.rs`, `validation_report.rs`, `variance_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
