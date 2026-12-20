<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `legacy_debentures.rs`, `legacy_dividends.rs`, `legacy_identifiers.rs`, `legacy_nominal_value.rs`, `legacy_posting_reconciliation.rs`, `legacy_reconstruction.rs`, `legacy_register.rs`, `legacy_reserves.rs`, `legacy_schema.rs`, `legacy_share_classes.rs`, `migration_evidence.rs`, `validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 1606.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve legal dates, ownership history and legacy IDs; compare joins and exact amounts, not just totals. Retry only original scoped action. Expose the mapped local interfaces: `legacy_debentures.rs`, `legacy_dividends.rs`, `legacy_identifiers.rs`, `legacy_nominal_value.rs`, `legacy_posting_reconciliation.rs`, `legacy_reconstruction.rs`, `legacy_register.rs`, `legacy_reserves.rs`, `legacy_schema.rs`, `legacy_share_classes.rs`, `migration_evidence.rs`, `validation.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `legacy_debentures.rs`, `legacy_dividends.rs`, `legacy_identifiers.rs`, `legacy_nominal_value.rs`, `legacy_posting_reconciliation.rs`, `legacy_reconstruction.rs`, `legacy_register.rs`, `legacy_reserves.rs`, `legacy_schema.rs`, `legacy_share_classes.rs`, `migration_evidence.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped durable record history and original operation proof
   ↓
Src Migration module boundary
   ↓
historical reconciliation and migration owners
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

Version `original_operation_id`, `source_record_id`, `target_record_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two share registers total the same units with different holder assignments. Block cutover and retain history unchanged until reconciled. In a synthetic composition fixture, import each previously qualified child (`legacy_debentures.rs`, `legacy_dividends.rs`, `legacy_identifiers.rs`, `legacy_nominal_value.rs`, `legacy_posting_reconciliation.rs`, `legacy_reconstruction.rs`, `legacy_register.rs`, `legacy_reserves.rs`, `legacy_schema.rs`, `legacy_share_classes.rs`, `migration_evidence.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
