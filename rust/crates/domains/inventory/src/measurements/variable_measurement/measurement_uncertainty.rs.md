<!-- Inventory measurement uncertainty contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the measurement uncertainty contract for Inventory `measurements/variable_measurement`. The planned target `src/measurements/variable_measurement/measurement_uncertainty.rs` appears in the pinned master at source line 1080.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. Carry measurement uncertainty as an explicit typed record of the measurements / variable measurement boundary, retaining its evidence status and original subject.

# Integration

~~~text
authorized measurements and qualified unit/packaging definitions
   ↓
Inventory measurement uncertainty contract
   ↓
exact measured stock candidates
~~~

# Scalability

No semantic limit is imposed on eligible measurement uncertainty work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved. Verify the measurement uncertainty result tracks its own scoped evidence; an unavailable owner result stays unresolved.
