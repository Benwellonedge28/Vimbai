<!-- Observations measurements interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped observations measurements public surface, including humidity_observation.rs, occupancy_observation.rs, tank_level_observation.rs, temperature_observation.rs, volume_observation.rs, weight_observation.rs. The pinned owner design declares `src/observations/measurements/mod.rs` at line 2255.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. Expose these mapped children: `humidity_observation.rs`, `occupancy_observation.rs`, `tank_level_observation.rs`, `temperature_observation.rs`, `volume_observation.rs`, `weight_observation.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
authorized measurements and qualified unit/packaging definitions
   ↓
Observations measurements interface boundary
   ↓
exact measured stock candidates
~~~

# Scalability

No semantic limit is imposed on eligible observations / measurements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved. For observations measurements, use the following isolated fixture assertion: Import the named documented public surface for humidity_observation.rs, occupancy_observation.rs, tank_level_observation.rs, temperature_observation.rs, volume_observation.rs, weight_observation.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
