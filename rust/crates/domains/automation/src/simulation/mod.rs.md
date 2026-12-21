# Ownership

This file owns the simulation module surface contract for Automation `simulation`. The planned target `src/simulation/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1838.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1838](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1838).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. Expose mapped local interfaces: `approval_prediction.rs`, `predicted_effect.rs`, `resource_estimate.rs`, `simulated_action.rs`, `simulated_branch.rs`, `simulated_condition.rs`, `simulated_trigger.rs`, `simulation_context.rs`, `simulation_limitation.rs`, `simulation_plan.rs`, `simulation_request.rs`, `simulation_result.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: approval_prediction.rs, predicted_effect.rs, resource_estimate.rs, simulated_action.rs, simulated_branch.rs, simulated_condition.rs, simulated_trigger.rs, simulation_context.rs, simulation_limitation.rs, simulation_plan.rs, simulation_request.rs, simulation_result.rs. Hypothetical context and outcome descriptors are separate from committed results and actual action evidence. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `approval_prediction.rs.md`, `predicted_effect.rs.md`, `resource_estimate.rs.md`, `simulated_action.rs.md`, `simulated_branch.rs.md`, `simulated_condition.rs.md`, `simulated_trigger.rs.md`, `simulation_context.rs.md`, `simulation_limitation.rs.md`, `simulation_plan.rs.md`, `simulation_request.rs.md`, `simulation_result.rs.md`.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
simulation module surface
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible simulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageUnknown`, `UnsafeInput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `SnapshotId`, `LegacyDefinitionRef`, `ModelEdition`, `OutcomeKind`, `Coverage`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [Q](../../AUTOMATION-ACCEPTANCE-163.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Prediction approved label with actual approval outcome absent remains a hypothetical descriptor only.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#q`. This is design qualification only; execution and owner acceptance remain NotRun.
