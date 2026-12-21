# Ownership

This file owns the simulation module surface contract for Workflow `simulation`. The planned target `src/simulation/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2319.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2319](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2319).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Expose mapped local interfaces: `compensation_simulation.rs`, `failure_scenario.rs`, `route_simulation.rs`, `simulated_action.rs`, `simulated_clock_binding.rs`, `simulated_event.rs`, `simulated_participant.rs`, `simulation_context.rs`, `simulation_instance.rs`, `simulation_report.rs`, `simulation_request.rs`, `simulation_trace.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: compensation_simulation.rs, failure_scenario.rs, route_simulation.rs, simulated_action.rs, simulated_clock_binding.rs, simulated_event.rs, simulated_participant.rs, simulation_context.rs, simulation_instance.rs, simulation_report.rs, simulation_request.rs, simulation_trace.rs. Simulation interfaces retain hypothetical outcome metadata separately from actual workflow or owner evidence. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `compensation_simulation.rs.md`, `failure_scenario.rs.md`, `route_simulation.rs.md`, `simulated_action.rs.md`, `simulated_clock_binding.rs.md`, `simulated_event.rs.md`, `simulated_participant.rs.md`, `simulation_context.rs.md`, `simulation_instance.rs.md`, `simulation_report.rs.md`, `simulation_request.rs.md`, `simulation_trace.rs.md`.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
simulation module surface
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible simulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A hypothetical success prediction exists and real receipt absent; simulation never becomes actual result.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
