<!-- Src Ingestion interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `deduplication.rs`, `idempotency_key.rs`, `ingestion_batch.rs`, `ingestion_contract.rs`, `ingestion_receipt.rs`, `ingestion_report.rs`, `observation_envelope.rs`, `quarantine.rs`, `reconciliation.rs`, `rejection.rs`, `sequence_tracking.rs`. The pinned owner design declares `src/ingestion/mod.rs` at line 796.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve raw units, provenance and quality; high/low ordering, quote-side meaning and valid currency must be checked before promoting. No quote implies execution or settlement. Expose only the mapped local interfaces: `deduplication.rs`, `idempotency_key.rs`, `ingestion_batch.rs`, `ingestion_contract.rs`, `ingestion_receipt.rs`, `ingestion_report.rs`, `observation_envelope.rs`, `quarantine.rs`, `reconciliation.rs`, `rejection.rs`, `sequence_tracking.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `deduplication.rs`, `idempotency_key.rs`, `ingestion_batch.rs`, `ingestion_contract.rs`, `ingestion_receipt.rs`, `ingestion_report.rs`, `observation_envelope.rs`, `quarantine.rs`, `reconciliation.rs`, `rejection.rs`, `sequence_tracking.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
raw finite market observations and approved feed schema
   ↓
Src Ingestion interface composition
   ↓
qualified observation store and valuation inputs
~~~

# Scalability

No semantic limit is imposed on eligible ingestion module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidObservation`, `DuplicateConflict`, `UnknownUnits`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `observed_at`, `quote_currency`, `lot_unit`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two payloads share provider sequence but differ in price. Retain conflict and provenance, do not emit either as a newly qualified revision. For this module, compare closure over `deduplication.rs`, `idempotency_key.rs`, `ingestion_batch.rs`, `ingestion_contract.rs`, `ingestion_receipt.rs`, `ingestion_report.rs`, `observation_envelope.rs`, `quarantine.rs`, `reconciliation.rs`, `rejection.rs`, `sequence_tracking.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
