<!-- Interoperability / interchange manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns the interchange manifest contract for Workflow `interoperability`. The planned target `src/interoperability/interchange_manifest.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2719.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No protected effect is executed here.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Carry interchange manifest as an explicit interoperability record within approved scope, keeping planned, acknowledged and independently applied states separate. Record or project local review/task history only; no workflow execution, scheduling effect, granting access, or external communication follows.

# Integration

~~~text
qualified historical records and inert scenario inputs
   ↓
Interoperability / interchange manifest
   ↓
reviewed compatibility/metrics and migration
~~~

# Scalability

No semantic limit is imposed on eligible interchange manifest work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/interoperability/interchange_manifest.rs, use an isolated fixture for this contract: Carry interchange manifest as an explicit interoperability record within approved scope, keeping planned, acknowledged and independently applied states separate. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
