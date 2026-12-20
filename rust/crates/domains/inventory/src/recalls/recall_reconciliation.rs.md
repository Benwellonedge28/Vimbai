<!-- Recall Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the recall reconciliation contract for Inventory `recalls`. The pinned owner design declares `src/recalls/recall_reconciliation.rs` at line 1205.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. For recall reconciliation, reconcile exact original references and amounts by cutoff; mismatched linkage or unexplained residual remains independently visible.

# Integration

~~~text
recorded inspection, ownership and lot/serial evidence
   ↓
Recall Reconciliation
   ↓
authorized quality status and traceability
~~~

# Scalability

No semantic limit is imposed on eligible recall reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One recalled lot is held, including linked descendants. An unrelated lot of same product remains separately assessed; delivery receipt cannot remove the hold or certify safety. For the recall reconciliation boundary, assert the named invariant without changing owner state; record missing coverage separately.
