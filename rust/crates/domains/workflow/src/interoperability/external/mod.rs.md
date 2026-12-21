<!-- Src Interoperability External interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `external_capability_mapping.rs`, `external_process_reference.rs`, `external_state_mapping.rs`, `interoperability_validation.rs`. The pinned owner design declares `src/interoperability/external/mod.rs` at line 2742.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Expose mapped local interfaces: `external_capability_mapping.rs`, `external_process_reference.rs`, `external_state_mapping.rs`, `interoperability_validation.rs`. Importing a module is inert and gives no execution authority. Verify the declared composition of these previously qualified child contracts: `external_capability_mapping.rs`, `external_process_reference.rs`, `external_state_mapping.rs`, `interoperability_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified historical records and inert scenario inputs
   ↓
Src Interoperability External interface composition
   ↓
reviewed compatibility/metrics and migration
~~~

# Scalability

No semantic limit is imposed on eligible interoperability / external module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import a fixture with an unsupported executable operation and validate without running it. Equal completed counts with differing receipts block cutover. For this module, compare closure over `external_capability_mapping.rs`, `external_process_reference.rs`, `external_state_mapping.rs`, `interoperability_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
