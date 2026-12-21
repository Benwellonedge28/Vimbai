<!-- Biological asset reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the biological asset reference contract for Inventory `agricultural_stock`. The pinned owner design declares `src/agricultural_stock/biological_asset_reference.rs` at line 2341.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. Link qualified biological asset reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

# Integration

~~~text
authorized measurements and qualified unit/packaging definitions
   ↓
Biological asset reference
   ↓
exact measured stock candidates
~~~

# Scalability

No semantic limit is imposed on eligible biological asset reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved. For biological asset reference, run the following synthetic assertion without contacting real owners or providers: Compare same-valued records from two source identities. Only the matching owner reference qualifies; replay that accepted reference and observe no additional effect.
