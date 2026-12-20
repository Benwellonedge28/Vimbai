<!-- Src Batches interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch.rs`, `batch_condition.rs`, `batch_identity.rs`, `batch_provenance.rs`, `batch_quantity.rs`, `batch_registry.rs`, `production_batch_reference.rs`, `supplier_batch_reference.rs`. The pinned owner design declares `src/batches/mod.rs` at line 961.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. Expose these mapped children: `batch.rs`, `batch_condition.rs`, `batch_identity.rs`, `batch_provenance.rs`, `batch_quantity.rs`, `batch_registry.rs`, `genealogy/`, `lifecycle/`, `production_batch_reference.rs`, `supplier_batch_reference.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `batch.rs`, `batch_condition.rs`, `batch_identity.rs`, `batch_provenance.rs`, `batch_quantity.rs`, `batch_registry.rs`, `production_batch_reference.rs`, `supplier_batch_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
recorded inspection, ownership and lot/serial evidence
   ↓
Src Batches interface composition
   ↓
authorized quality status and traceability
~~~

# Scalability

No semantic limit is imposed on eligible batches module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One recalled lot is held, including linked descendants. An unrelated lot of same product remains separately assessed; delivery receipt cannot remove the hold or certify safety. For this module, compare closure over `batch.rs`, `batch_condition.rs`, `batch_identity.rs`, `batch_provenance.rs`, `batch_quantity.rs`, `batch_registry.rs`, `production_batch_reference.rs`, `supplier_batch_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
