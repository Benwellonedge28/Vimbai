<!-- Classification Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the classification binding contract for Inventory `storage_constraints/regulated_stock`. The pinned owner design declares `src/storage_constraints/regulated_stock/classification_binding.rs` at line 2304.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. Carry classification binding as an explicit typed record of the storage constraints / regulated stock boundary, retaining its evidence status and original subject.

# Integration

~~~text
recorded inspection, ownership and lot/serial evidence
   ↓
Classification Binding evidence boundary
   ↓
authorized quality status and traceability
~~~

# Scalability

No semantic limit is imposed on eligible classification binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** One recalled lot is held, including linked descendants. An unrelated lot of same product remains separately assessed; delivery receipt cannot remove the hold or certify safety. At the classification binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry classification binding as an explicit typed record of the storage constraints / regulated stock boundary, retaining its evidence status and original subject. Compare the independent source result, not an inferred write.
