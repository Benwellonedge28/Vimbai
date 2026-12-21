<!-- Checkpoint metrics; planned design only, no implementation claimed. -->

# Ownership

This file owns the checkpoint metrics contract for Offline Sync `observability`. The planned target `src/observability/checkpoint_metrics.rs` appears in the pinned master at source line 2391. The pinned owner design declares `src/observability/checkpoint_metrics.rs` at line 2391.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For checkpoint metrics, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Checkpoint metrics
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible checkpoint metrics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect. Module assertion: A verified source cut may be recorded in restoration metrics, but revoked target eligibility prevents counting it as an active writer advancement.
