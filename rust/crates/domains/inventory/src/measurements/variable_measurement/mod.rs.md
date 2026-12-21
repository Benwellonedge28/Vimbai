<!-- Src Measurements Variable Measurement composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `catch_weight.rs`, `measured_length.rs`, `measured_volume.rs`, `measurement_evidence.rs`, `measurement_uncertainty.rs`. The pinned owner design declares `src/measurements/variable_measurement/mod.rs` at line 1076.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. Expose these mapped children: `catch_weight.rs`, `measured_length.rs`, `measured_volume.rs`, `measurement_evidence.rs`, `measurement_uncertainty.rs`. Module load is inert and cannot alter stock, offer or approval. Preserve child authority for `catch_weight.rs`, `measured_length.rs`, `measured_volume.rs`, `measurement_evidence.rs`, `measurement_uncertainty.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
authorized measurements and qualified unit/packaging definitions
   ↓
Src Measurements Variable Measurement composition contract
   ↓
exact measured stock candidates
~~~

# Scalability

No semantic limit is imposed on eligible measurements / variable measurement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved. Independently exercise the boundary with `catch_weight.rs`, `measured_length.rs`, `measured_volume.rs`, `measurement_evidence.rs`, `measurement_uncertainty.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
