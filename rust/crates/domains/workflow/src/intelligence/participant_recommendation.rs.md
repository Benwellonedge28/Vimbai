# Ownership

This file owns the participant recommendation contract for Workflow `intelligence`. The planned target `src/intelligence/participant_recommendation.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 1743.


Exact planned placement: [pinned master](../../WORKFLOW-DESIGN.md) at source line 1743; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Qualify participant recommendation against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

Reconciliation rule: A candidate participant descriptor is advisory and retains the reviewed task edition and its source record; a new candidate does not replace a recorded assignment.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
participant recommendation
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible participant recommendation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Task T revision 3 is assigned to staff reference A. Candidate B for revision 2 remains historical and assignment A remains unchanged.

Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
