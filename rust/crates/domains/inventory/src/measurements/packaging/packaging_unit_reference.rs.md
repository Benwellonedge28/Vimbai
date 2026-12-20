<!-- Inventory packaging unit reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the packaging unit reference contract for Inventory `measurements/packaging`. The planned target `src/measurements/packaging/packaging_unit_reference.rs` appears in the pinned master at source line 1071.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. Link qualified packaging unit reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation

# Integration

~~~text
authorized measurements and qualified unit/packaging definitions
   ↓
Inventory packaging unit reference contract
   ↓
exact measured stock candidates
~~~

# Scalability

No semantic limit is imposed on eligible packaging unit reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved. Check the packaging unit reference boundary against the named owner proof.
