<!-- Src Recalls interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `recall_reconciliation.rs`, `stock_restriction.rs`. The pinned owner design declares `src/recalls/mod.rs` at line 1195.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. Expose these mapped children: `affected_batch.rs`, `affected_item.rs`, `affected_serial.rs`, `customer_disclosure_binding.rs`, `recall_completion.rs`, `recall_reconciliation.rs`, `recall_reference.rs`, `recall_scope.rs`, `return_coordination.rs`, `stock_restriction.rs`, `traceability_binding.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `recall_reconciliation.rs`, `stock_restriction.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
recorded inspection, ownership and lot/serial evidence
   ↓
Src Recalls interface composition
   ↓
authorized quality status and traceability
~~~

# Scalability

No semantic limit is imposed on eligible recalls module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One recalled lot is held, including linked descendants. An unrelated lot of same product remains separately assessed; delivery receipt cannot remove the hold or certify safety. For this module, compare closure over `recall_reconciliation.rs`, `stock_restriction.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
