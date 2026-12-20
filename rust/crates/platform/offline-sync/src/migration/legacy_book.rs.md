<!-- Legacy book; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy book contract for Offline Sync `migration`. The planned target `src/migration/legacy_book.rs` appears in the pinned master at source line 2484. The pinned owner design declares `src/migration/legacy_book.rs` at line 2484.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For legacy book, bind the migration record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Legacy book
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible legacy book work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect. Module assertion: Preserve old Book identity and provisionally mapped history in the isolated target; verified migrated contents do not activate a revoked writer or change Book classification.
