<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `classification_mapping.rs`, `decimal_conversion.rs`, `duplicate_resolution.rs`, `historical_import.rs`, `legacy_register.rs`, `migration_validation.rs`, `opening_measurement.rs`. The pinned owner design declares `src/migration/mod.rs` at line 796.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Restore preserves history but not writer authority. Reject switched components or mismatched owner links even if totals and counts remain equal. Expose the mapped local interfaces: `classification_mapping.rs`, `decimal_conversion.rs`, `duplicate_resolution.rs`, `historical_import.rs`, `legacy_register.rs`, `migration_validation.rs`, `opening_measurement.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `classification_mapping.rs`, `decimal_conversion.rs`, `duplicate_resolution.rs`, `historical_import.rs`, `legacy_register.rs`, `migration_validation.rs`, `opening_measurement.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified snapshot and scoped asset change evidence
   ↓
Src Migration module boundary
   ↓
recoverable registry and cutover review
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `original_operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A migration swaps two components of identical value. Block activation; resuming a previously committed asset change by original ID returns one effect. In a synthetic composition fixture, import each previously qualified child (`classification_mapping.rs`, `decimal_conversion.rs`, `duplicate_resolution.rs`, `historical_import.rs`, `legacy_register.rs`, `migration_validation.rs`, `opening_measurement.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
