<!-- Inventory return authorisation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the return authorisation reference contract for Inventory `returns`. The planned target `src/returns/return_authorisation_reference.rs` appears in the pinned master at source line 1221.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. Link qualified return authorisation reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation

# Integration

~~~text
recorded inspection, ownership and lot/serial evidence
   ↓
Inventory return authorisation reference contract
   ↓
authorized quality status and traceability
~~~

# Scalability

No semantic limit is imposed on eligible return authorisation reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: One recalled lot is held, including linked descendants. An unrelated lot of same product remains separately assessed; delivery receipt cannot remove the hold or certify safety. Check the return authorisation reference boundary against the named owner proof.
