<!-- Workflow interoperability validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the interoperability validation contract for Workflow `interoperability/external`. The planned target `src/interoperability/external/interoperability_validation.rs` appears in the pinned master at source line 2746.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Carry interoperability validation as an explicit interoperability / external record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Integration

~~~text
qualified historical records and inert scenario inputs
   ↓
Workflow interoperability validation contract
   ↓
reviewed compatibility/metrics and migration
~~~

# Scalability

No semantic limit is imposed on eligible interoperability validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Import a fixture with an unsupported executable operation and validate without running it. Equal completed counts with differing receipts block cutover. Verify the interoperability validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
