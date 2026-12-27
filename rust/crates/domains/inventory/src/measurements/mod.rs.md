# measurements/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files that exist here.

<!-- Src Measurements composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `base_unit_reference.rs`, `conversion_reference.rs`, `measurement_context.rs`, `measurement_precision.rs`, `stock_quantity.rs`, `transaction_unit_reference.rs`. The pinned owner design declares `src/measurements/mod.rs` at line 1061.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. Expose these mapped children: `base_unit_reference.rs`, `conversion_reference.rs`, `measurement_context.rs`, `measurement_precision.rs`, `packaging/`, `stock_quantity.rs`, `transaction_unit_reference.rs`, `validation/`, `variable_measurement/`. Module load is inert and cannot alter stock, offer or approval. Preserve child authority for `base_unit_reference.rs`, `conversion_reference.rs`, `measurement_context.rs`, `measurement_precision.rs`, `stock_quantity.rs`, `transaction_unit_reference.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
authorized measurements and qualified unit/packaging definitions
   ↓
Src Measurements composition contract
   ↓
exact measured stock candidates
~~~

# Scalability

No semantic limit is imposed on eligible measurements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved. Independently exercise the boundary with `base_unit_reference.rs`, `conversion_reference.rs`, `measurement_context.rs`, `measurement_precision.rs`, `stock_quantity.rs`, `transaction_unit_reference.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
